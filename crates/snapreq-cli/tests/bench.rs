//! End-to-end tests of `snapreq bench`.
#![allow(clippy::unwrap_used)] // test helpers outside #[test] fns

use std::convert::Infallible;
use std::net::SocketAddr;
use std::process::{Output, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use bytes::Bytes;
use http_body_util::Full;
use hyper::service::service_fn;
use hyper_util::rt::TokioIo;
use tokio::net::TcpListener;

/// `/ok`: 200. `/flaky`: 503 for every second request.
async fn server() -> SocketAddr {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let hits = Arc::new(AtomicUsize::new(0));
    tokio::spawn(async move {
        loop {
            let (tcp, _) = listener.accept().await.unwrap();
            tcp.set_nodelay(true).unwrap();
            let hits = hits.clone();
            tokio::spawn(async move {
                let svc = service_fn(move |req: hyper::Request<hyper::body::Incoming>| {
                    let n = hits.fetch_add(1, Ordering::SeqCst);
                    async move {
                        let status = if req.uri().path() == "/flaky" && n % 2 == 1 {
                            503
                        } else {
                            200
                        };
                        Ok::<_, Infallible>(
                            hyper::Response::builder()
                                .status(status)
                                .body(Full::new(Bytes::from_static(b"{\"ok\":true}")))
                                .unwrap(),
                        )
                    }
                });
                let _ = hyper::server::conn::http1::Builder::new()
                    .serve_connection(TokioIo::new(tcp), svc)
                    .await;
            });
        }
    });
    addr
}

async fn run(args: &[&str]) -> Output {
    let args: Vec<String> = args.iter().map(|a| (*a).to_owned()).collect();
    tokio::task::spawn_blocking(move || {
        std::process::Command::new(env!("CARGO_BIN_EXE_snapreq"))
            .args(&args)
            .env_remove("SNAPREQ_LOG")
            .stdin(Stdio::null())
            .output()
            .unwrap()
    })
    .await
    .unwrap()
}

fn out(o: &Output) -> String {
    String::from_utf8_lossy(&o.stdout).into_owned()
}

fn err(o: &Output) -> String {
    String::from_utf8_lossy(&o.stderr).into_owned()
}

#[tokio::test]
async fn prints_a_summary() {
    let addr = server().await;
    let url = format!("http://{addr}/ok");
    let o = run(&["bench", &url, "-n", "20", "-C", "4", "--color", "never"]).await;
    assert_eq!(o.status.code(), Some(0), "{}", err(&o));
    let text = out(&o);
    for part in [
        "Summary",
        "20 responses, 0 errors",
        "all requests done",
        "Latency (ms)",
        "p99.9",
        "total",
        "Distribution",
        "Status codes",
        "200  20",
    ] {
        assert!(text.contains(part), "missing {part:?} in\n{text}");
    }
    assert!(
        err(&o).contains(&format!("bench GET {url}: 20 requests, 4 workers")),
        "{}",
        err(&o)
    );
}

#[tokio::test]
async fn json_report() {
    let addr = server().await;
    let url = format!("http://{addr}/flaky");
    let o = run(&["bench", &url, "-n", "10", "-C", "1", "--format", "json"]).await;
    assert_eq!(o.status.code(), Some(0), "{}", err(&o));
    let doc: serde_json::Value = serde_json::from_str(&out(&o)).unwrap();
    assert_eq!(doc["request"], format!("GET {url}"));
    assert_eq!(doc["end"], "requests");
    assert_eq!(doc["responses"], 10);
    assert_eq!(doc["status_codes"]["200"], 5);
    assert_eq!(doc["status_codes"]["503"], 5);
    assert!(doc["latency"]["p99_ms"].as_f64().unwrap() > 0.0);
    assert!(doc["requests_per_sec"].as_f64().unwrap() > 0.0);

    // --fail turns error statuses into exit code 4.
    let o = run(&[
        "bench", &url, "-n", "4", "-C", "1", "--fail", "--format", "json",
    ])
    .await;
    assert_eq!(o.status.code(), Some(4), "{}", err(&o));
}

#[tokio::test]
async fn collection_checks_run_on_every_response() {
    let addr = server().await;
    let dir = std::env::temp_dir().join(format!("snapreq-bench-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("snapreq.toml"),
        format!("format = 1\nname = \"B\"\n[vars]\nbase = \"http://{addr}\"\n"),
    )
    .unwrap();
    std::fs::write(
        dir.join("flaky.toml"),
        "url = \"{{base}}/flaky\"\n[assert]\nstatus = 200\n",
    )
    .unwrap();
    let o = run(&[
        "bench",
        "-c",
        dir.to_str().unwrap(),
        "flaky",
        "-n",
        "6",
        "-C",
        "1",
        "--color",
        "never",
    ])
    .await;
    assert_eq!(o.status.code(), Some(7), "{}", err(&o));
    let text = out(&o);
    assert!(text.contains("Failed checks (3 of 6 responses)"), "{text}");
    assert!(text.contains("✗ status equals 200"), "{text}");
    let _ = std::fs::remove_dir_all(&dir);
}

#[tokio::test]
async fn unreachable_servers_and_bad_options() {
    let closed = TcpListener::bind("127.0.0.1:0")
        .await
        .unwrap()
        .local_addr()
        .unwrap();
    let url = format!("http://{closed}/");
    let o = run(&["bench", &url, "-n", "3", "--color", "never"]).await;
    assert_eq!(o.status.code(), Some(5), "{}", err(&o));
    assert!(out(&o).contains("0 responses, 3 errors"), "{}", out(&o));
    assert!(out(&o).contains("Errors"), "{}", out(&o));

    for bad in [
        &["-C", "0"][..],
        &["--rate=-2"],
        &["--duration", "0"],
        &["--export", "curl"],
        &["-v"],
    ] {
        let mut args = vec!["bench", url.as_str()];
        args.extend_from_slice(bad);
        let o = run(&args).await;
        assert_eq!(o.status.code(), Some(3), "{bad:?}: {}", err(&o));
    }
}
