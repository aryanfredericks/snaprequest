//! Load tests (`snapreq_test::bench`) against a local server.
#![allow(clippy::unwrap_used)] // test helpers outside #[test] fns

use std::convert::Infallible;
use std::net::SocketAddr;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use bytes::Bytes;
use http_body_util::Full;
use hyper::service::service_fn;
use hyper_util::rt::TokioIo;
use snapreq_collection::AssertSpec;
use snapreq_core::{Client, ClientConfig, Request};
use snapreq_test::Assertions;
use snapreq_test::bench::{self, Counters, End, Options};
use tokio::net::TcpListener;

#[derive(Default)]
struct Load {
    in_flight: AtomicUsize,
    peak: AtomicUsize,
    hits: AtomicUsize,
}

/// `/ok`; `/slow` waits 300 ms; `/flaky` answers 418 to every second call.
async fn start() -> (SocketAddr, Arc<Load>) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let load = Arc::new(Load::default());
    let shared = load.clone();
    tokio::spawn(async move {
        loop {
            let (s, _) = listener.accept().await.unwrap();
            s.set_nodelay(true).unwrap();
            let load = shared.clone();
            tokio::spawn(async move {
                let svc = service_fn(move |req: hyper::Request<hyper::body::Incoming>| {
                    let load = load.clone();
                    async move {
                        let now = load.in_flight.fetch_add(1, Ordering::SeqCst) + 1;
                        load.peak.fetch_max(now, Ordering::SeqCst);
                        let hit = load.hits.fetch_add(1, Ordering::SeqCst);
                        let mut status = 200;
                        match req.uri().path() {
                            "/slow" => tokio::time::sleep(Duration::from_millis(300)).await,
                            "/flaky" if hit % 2 == 1 => status = 418,
                            _ => tokio::time::sleep(Duration::from_millis(2)).await,
                        }
                        load.in_flight.fetch_sub(1, Ordering::SeqCst);
                        let mut resp = hyper::Response::new(Full::new(Bytes::from_static(b"ok")));
                        *resp.status_mut() = hyper::StatusCode::from_u16(status).unwrap();
                        Ok::<_, Infallible>(resp)
                    }
                });
                let _ = hyper::server::conn::http1::Builder::new()
                    .serve_connection(TokioIo::new(s), svc)
                    .await;
            });
        }
    });
    (addr, load)
}

fn client(concurrency: usize) -> Client {
    Client::new(ClientConfig {
        pool_max_idle_per_host: concurrency,
        ..ClientConfig::default()
    })
    .unwrap()
}

fn options(concurrency: usize, requests: Option<u64>, duration: Option<f64>) -> Options {
    Options {
        concurrency,
        requests,
        duration: duration.map(Duration::from_secs_f64),
        ..Options::default()
    }
}

async fn run(
    addr: SocketAddr,
    path: &str,
    o: Options,
    assertions: Option<Assertions>,
) -> bench::Report {
    let request = Request::get(format!("http://{addr}{path}"));
    bench::run(
        &client(o.concurrency),
        request,
        assertions,
        o,
        Arc::new(Counters::default()),
        std::future::pending(),
    )
    .await
}

#[tokio::test]
async fn sends_the_requested_number_with_bounded_concurrency() {
    let (addr, load) = start().await;
    let r = run(addr, "/ok", options(5, Some(60), None), None).await;
    assert_eq!(r.end, End::Requests);
    assert_eq!(r.responses, 60);
    assert_eq!(r.errors, 0);
    assert_eq!(r.abandoned, 0);
    assert_eq!(r.status_codes.get(&200), Some(&60));
    assert_eq!(load.hits.load(Ordering::SeqCst), 60);
    assert!(load.peak.load(Ordering::SeqCst) <= 5);
    // Connections are reused: one per worker at most.
    assert!((1..=5).contains(&r.connections), "{}", r.connections);
    assert!(r.latency.min_ms >= 1.0 && r.latency.min_ms <= r.latency.p50_ms);
    assert!(r.latency.p50_ms <= r.latency.p99_ms && r.latency.p99_ms <= r.latency.max_ms);
    assert_eq!(r.buckets.iter().map(|b| b.count).sum::<u64>(), 60);
    assert!(r.requests_per_sec > 0.0);
    assert!(r.bytes_received > 0 && r.bytes_sent > 0);
}

#[tokio::test]
async fn keeps_to_the_rate() {
    let (addr, _) = start().await;
    let mut o = options(4, Some(10), None);
    o.rate = Some(50.0);
    let r = run(addr, "/ok", o, None).await;
    assert_eq!(r.responses, 10);
    // The tenth request is due 9/50 s after the first.
    assert!(r.duration_secs >= 0.18, "{}", r.duration_secs);
    assert!(r.requests_per_sec <= 60.0, "{}", r.requests_per_sec);
}

#[tokio::test]
async fn latency_correction_counts_from_the_schedule() {
    let (addr, _) = start().await;
    // One worker, 300 ms responses, 20 requests a second: each request is later than the last.
    let mut o = options(1, Some(3), None);
    o.rate = Some(20.0);
    o.latency_correction = true;
    let r = run(addr, "/slow", o, None).await;
    assert_eq!(r.responses, 3);
    // The third was due at 100 ms and answered after ~900 ms.
    assert!(r.latency.max_ms >= 700.0, "{:?}", r.latency);
}

#[tokio::test]
async fn duration_abandons_requests_in_flight() {
    let (addr, _) = start().await;
    let r = run(addr, "/slow", options(3, None, Some(0.45)), None).await;
    assert_eq!(r.end, End::Duration);
    assert_eq!(r.responses, 3);
    assert_eq!(r.abandoned, 3);
    assert!(
        r.duration_secs >= 0.45 && r.duration_secs < 1.0,
        "{}",
        r.duration_secs
    );
}

#[tokio::test]
async fn stops_when_told() {
    let (addr, _) = start().await;
    let o = options(2, Some(1000), None);
    let r = bench::run(
        &client(2),
        Request::get(format!("http://{addr}/slow")),
        None,
        o,
        Arc::new(Counters::default()),
        tokio::time::sleep(Duration::from_millis(100)),
    )
    .await;
    assert_eq!(r.end, End::Interrupted);
    assert_eq!(r.responses, 0);
    assert_eq!(r.abandoned, 2);
}

#[tokio::test]
async fn counts_errors_statuses_and_failed_checks() {
    let (addr, _) = start().await;
    #[derive(serde::Deserialize)]
    struct F {
        assert: AssertSpec,
    }
    let spec = toml::from_str::<F>("[assert]\nstatus = 200\n")
        .unwrap()
        .assert;
    let counters = Arc::new(Counters::default());
    let r = bench::run(
        &client(1),
        Request::get(format!("http://{addr}/flaky")),
        Some(Assertions::compile(&spec).unwrap()),
        options(1, Some(10), None),
        counters.clone(),
        std::future::pending(),
    )
    .await;
    assert_eq!(r.status_codes.get(&200), Some(&5));
    assert_eq!(r.status_codes.get(&418), Some(&5));
    assert_eq!(r.http_errors(), 5);
    assert_eq!(r.assertion_failures, 5);
    assert_eq!(r.failed_checks.values().sum::<u64>(), 5);
    assert_eq!(counters.done(), 10);

    // Nothing listens on this port.
    let closed = TcpListener::bind("127.0.0.1:0")
        .await
        .unwrap()
        .local_addr()
        .unwrap();
    let r = run(closed, "/", options(2, Some(6), None), None).await;
    assert_eq!(r.responses, 0);
    assert_eq!(r.errors, 6);
    assert_eq!(r.error_kinds.values().sum::<u64>(), 6);
    assert!(r.buckets.is_empty());
}
