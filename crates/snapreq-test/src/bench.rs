//! Load testing: send one request many times from concurrent workers and summarize the latencies
//! (PLAN P10.5, ADR-037).
//!
//! Each worker takes the next request number from a shared counter, waits for its slot when a
//! rate is set, sends the request and records the result in its own statistics; the statistics
//! are merged when every worker has stopped. Latencies go into an [`hdrhistogram`] in
//! microseconds (1 µs to 1 h, three significant digits).

use std::collections::BTreeMap;
use std::future::Future;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

use hdrhistogram::Histogram;
use serde::Serialize;
use snapreq_core::{Client, Request};
use tokio::sync::watch;

use crate::Assertions;

/// The largest latency recorded exactly: one hour, in microseconds. Longer ones are clamped.
const MAX_MICROS: u64 = 3_600_000_000;
/// Distinct error messages kept; the rest are counted as "other errors".
const MAX_ERROR_KINDS: usize = 20;
/// Bars of [`Report::buckets`].
const BUCKETS: usize = 10;

/// What to send and when to stop.
#[derive(Debug, Clone, PartialEq)]
pub struct Options {
    /// Workers sending at the same time (at least 1).
    pub concurrency: usize,
    /// Stop after this many requests.
    pub requests: Option<u64>,
    /// Stop after this long; requests still in flight are abandoned.
    pub duration: Option<Duration>,
    /// Requests per second across all workers. `None`: as fast as the workers can.
    pub rate: Option<f64>,
    /// With a rate, measure each latency from the moment its request was due rather than from
    /// when it was sent, so a server that falls behind the schedule shows in the latencies
    /// (no coordinated omission).
    pub latency_correction: bool,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            concurrency: 10,
            requests: None,
            duration: None,
            rate: None,
            latency_correction: false,
        }
    }
}

impl Options {
    /// Checks the options; the message explains the first problem.
    pub fn validate(&self) -> Result<(), String> {
        if self.concurrency == 0 {
            return Err("the concurrency must be at least 1".into());
        }
        if self.requests == Some(0) {
            return Err("the number of requests must be at least 1".into());
        }
        if self.duration.is_some_and(|d| d.is_zero()) {
            return Err("the duration must be more than 0 seconds".into());
        }
        if let Some(rate) = self.rate
            && !(rate.is_finite() && rate > 0.0)
        {
            return Err("the rate must be a number of requests per second above 0".into());
        }
        if self.latency_correction && self.rate.is_none() {
            return Err("latency correction needs a rate".into());
        }
        if self.requests.is_none() && self.duration.is_none() {
            return Err("give a number of requests or a duration".into());
        }
        Ok(())
    }
}

/// Live counters, readable while a benchmark runs (for a progress line).
#[derive(Debug, Default)]
pub struct Counters {
    /// Responses received (any status).
    pub responses: AtomicU64,
    /// Requests that failed without a response.
    pub errors: AtomicU64,
}

impl Counters {
    /// Responses plus errors.
    pub fn done(&self) -> u64 {
        self.responses.load(Ordering::Relaxed) + self.errors.load(Ordering::Relaxed)
    }
}

/// Why a benchmark stopped.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum End {
    /// Every requested request was sent and answered (or failed).
    Requests,
    /// The duration ran out.
    Duration,
    /// The caller's stop future finished (Ctrl-C).
    Interrupted,
}

/// Latency summary in milliseconds.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Latency {
    pub min_ms: f64,
    pub mean_ms: f64,
    pub stdev_ms: f64,
    pub max_ms: f64,
    pub p50_ms: f64,
    pub p75_ms: f64,
    pub p90_ms: f64,
    pub p95_ms: f64,
    pub p99_ms: f64,
    pub p999_ms: f64,
}

/// One bar of the latency distribution: responses up to `upper_ms`.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Bucket {
    pub upper_ms: f64,
    pub count: u64,
}

/// The result of a benchmark.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Report {
    pub end: End,
    pub concurrency: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rate: Option<f64>,
    pub latency_correction: bool,
    /// From the first request to the last result.
    pub duration_secs: f64,
    /// Responses received (any status).
    pub responses: u64,
    /// Requests that failed without a response.
    pub errors: u64,
    /// Requests abandoned in flight when the duration ran out or on interruption.
    pub abandoned: u64,
    /// Results (responses and errors) per second.
    pub requests_per_sec: f64,
    /// Latency of the responses (errors are not included).
    pub latency: Latency,
    /// Time to the first response byte, from the end of sending.
    pub wait: Latency,
    pub buckets: Vec<Bucket>,
    /// Responses by status code.
    pub status_codes: BTreeMap<u16, u64>,
    /// Errors by message; at most 20 messages, the rest under "other errors".
    pub error_kinds: BTreeMap<String, u64>,
    /// Responses with at least one failed `[assert]` check.
    pub assertion_failures: u64,
    /// Failed checks by `subject check`.
    pub failed_checks: BTreeMap<String, u64>,
    /// New connections opened (DNS, TCP, TLS), as opposed to reused ones.
    pub connections: u64,
    /// Bytes sent (headers and bodies).
    pub bytes_sent: u64,
    /// Bytes received on the wire (headers and bodies).
    pub bytes_received: u64,
}

impl Report {
    /// Responses with a status of 400 or more.
    pub fn http_errors(&self) -> u64 {
        self.status_codes.range(400..).map(|(_, n)| n).sum()
    }
}

/// One worker's statistics.
#[derive(Debug)]
struct Stats {
    latency: Histogram<u64>,
    wait: Histogram<u64>,
    status_codes: BTreeMap<u16, u64>,
    error_kinds: BTreeMap<String, u64>,
    errors: u64,
    abandoned: u64,
    assertion_failures: u64,
    failed_checks: BTreeMap<String, u64>,
    connections: u64,
    bytes_sent: u64,
    bytes_received: u64,
    last: Option<Instant>,
}

fn histogram() -> Histogram<u64> {
    // Fixed, valid bounds: 1 ≤ low, high ≥ 2·low, 3 significant figures.
    Histogram::new_with_bounds(1, MAX_MICROS, 3)
        .unwrap_or_else(|e| unreachable!("valid histogram bounds: {e}"))
}

fn micros(d: Duration) -> u64 {
    u64::try_from(d.as_micros()).unwrap_or(u64::MAX).max(1)
}

impl Stats {
    fn new() -> Self {
        Self {
            latency: histogram(),
            wait: histogram(),
            status_codes: BTreeMap::new(),
            error_kinds: BTreeMap::new(),
            errors: 0,
            abandoned: 0,
            assertion_failures: 0,
            failed_checks: BTreeMap::new(),
            connections: 0,
            bytes_sent: 0,
            bytes_received: 0,
            last: None,
        }
    }

    fn error(&mut self, message: String) {
        self.errors += 1;
        count_kind(&mut self.error_kinds, message, 1);
    }

    fn merge(&mut self, other: Stats) {
        // Same bounds on both sides, so adding cannot fail.
        let _ = self.latency.add(&other.latency);
        let _ = self.wait.add(&other.wait);
        for (k, n) in other.status_codes {
            *self.status_codes.entry(k).or_default() += n;
        }
        for (k, n) in other.error_kinds {
            count_kind(&mut self.error_kinds, k, n);
        }
        for (k, n) in other.failed_checks {
            *self.failed_checks.entry(k).or_default() += n;
        }
        self.errors += other.errors;
        self.abandoned += other.abandoned;
        self.assertion_failures += other.assertion_failures;
        self.connections += other.connections;
        self.bytes_sent += other.bytes_sent;
        self.bytes_received += other.bytes_received;
        self.last = self.last.max(other.last);
    }
}

fn count_kind(kinds: &mut BTreeMap<String, u64>, message: String, n: u64) {
    const OTHER: &str = "other errors";
    let key = if kinds.contains_key(&message) || kinds.len() < MAX_ERROR_KINDS {
        message
    } else {
        OTHER.to_owned()
    };
    *kinds.entry(key).or_default() += n;
}

fn summarize(h: &Histogram<u64>) -> Latency {
    if h.is_empty() {
        return Latency::default();
    }
    let ms = |us: u64| us as f64 / 1000.0;
    Latency {
        min_ms: ms(h.min()),
        mean_ms: h.mean() / 1000.0,
        stdev_ms: h.stdev() / 1000.0,
        max_ms: ms(h.max()),
        p50_ms: ms(h.value_at_quantile(0.50)),
        p75_ms: ms(h.value_at_quantile(0.75)),
        p90_ms: ms(h.value_at_quantile(0.90)),
        p95_ms: ms(h.value_at_quantile(0.95)),
        p99_ms: ms(h.value_at_quantile(0.99)),
        p999_ms: ms(h.value_at_quantile(0.999)),
    }
}

/// Ten bars from the fastest to the slowest response. They are equal-width up to the 99th
/// percentile; when slower responses lie far beyond it, the last bar collects them so a few
/// outliers do not squash the rest into one bar.
fn buckets(h: &Histogram<u64>) -> Vec<Bucket> {
    if h.is_empty() {
        return Vec::new();
    }
    let (min, max) = (h.min(), h.max());
    if h.equivalent(min, max) {
        // Every response took the same time, as far as the histogram can tell: one bar.
        return vec![Bucket {
            upper_ms: max as f64 / 1000.0,
            count: h.len(),
        }];
    }
    let p99 = h.value_at_quantile(0.99);
    // A tail bar only when the slowest response is more than twice as far out as the p99.
    let tail = (max - min) > 2 * (p99 - min) && !h.equivalent(min, p99);
    let (bars, top) = if tail {
        (BUCKETS - 1, p99)
    } else {
        (BUCKETS, max)
    };
    let width = (top - min) as f64 / bars as f64;
    let mut out: Vec<Bucket> = (1..=bars)
        .map(|i| Bucket {
            upper_ms: (min as f64 + width * i as f64) / 1000.0,
            count: 0,
        })
        .collect();
    if tail {
        out.push(Bucket {
            upper_ms: max as f64 / 1000.0,
            count: 0,
        });
    }
    for v in h.iter_recorded() {
        let value = v.value_iterated_to().clamp(min, max);
        let i = if value > top {
            BUCKETS - 1
        } else {
            (((value - min) as f64 / width) as usize).min(bars - 1)
        };
        out[i].count += v.count_at_value();
    }
    out
}

/// Shared by the workers.
#[derive(Debug)]
struct Plan {
    client: Client,
    request: Request,
    assertions: Option<Assertions>,
    options: Options,
    next: AtomicU64,
    start: Instant,
    counters: Arc<Counters>,
}

impl Plan {
    /// When request `n` is due, if a rate is set.
    fn due(&self, n: u64) -> Option<Instant> {
        self.options
            .rate
            .map(|rate| self.start + Duration::from_secs_f64(n as f64 / rate))
    }
}

async fn worker(plan: Arc<Plan>, mut stop: watch::Receiver<bool>) -> Stats {
    let mut stats = Stats::new();
    loop {
        if *stop.borrow() {
            break;
        }
        let n = plan.next.fetch_add(1, Ordering::Relaxed);
        if plan.options.requests.is_some_and(|max| n >= max) {
            break;
        }
        let due = plan.due(n);
        if let Some(due) = due {
            tokio::select! {
                () = tokio::time::sleep_until(due.into()) => {}
                _ = stop.wait_for(|s| *s) => break,
            }
        }
        let sent = Instant::now();
        let from = match due {
            Some(due) if plan.options.latency_correction => due.min(sent),
            _ => sent,
        };
        let result = tokio::select! {
            r = plan.client.execute(&plan.request) => r,
            _ = stop.wait_for(|s| *s) => {
                stats.abandoned += 1;
                break;
            }
        };
        let now = Instant::now();
        stats.last = Some(now);
        match result {
            Ok(response) => {
                stats.latency.saturating_record(micros(now - from));
                if let Some(wait) = response.timings.wait {
                    stats.wait.saturating_record(micros(wait));
                }
                *stats.status_codes.entry(response.status).or_default() += 1;
                if response.timings.connect.is_some() {
                    stats.connections += 1;
                }
                let s = &response.sizes;
                stats.bytes_sent += s.request_headers + s.request_body;
                stats.bytes_received += s.response_headers + s.response_body;
                if let Some(assertions) = &plan.assertions {
                    let failed: Vec<_> = assertions
                        .evaluate(&response)
                        .into_iter()
                        .filter(|o| !o.passed)
                        .collect();
                    if !failed.is_empty() {
                        stats.assertion_failures += 1;
                        for o in failed {
                            *stats
                                .failed_checks
                                .entry(format!("{} {}", o.subject, o.check))
                                .or_default() += 1;
                        }
                    }
                }
                plan.counters.responses.fetch_add(1, Ordering::Relaxed);
            }
            Err(e) => {
                stats.error(e.to_string());
                plan.counters.errors.fetch_add(1, Ordering::Relaxed);
            }
        }
    }
    stats
}

/// Sends `request` according to `options` and summarizes the results.
///
/// `assertions` are evaluated on every response. `counters` are updated as results arrive.
/// When `stop` finishes, requests in flight are abandoned and the report covers what finished.
/// The options must be [valid](Options::validate).
pub async fn run(
    client: &Client,
    request: Request,
    assertions: Option<Assertions>,
    options: Options,
    counters: Arc<Counters>,
    stop: impl Future<Output = ()>,
) -> Report {
    let concurrency = options.concurrency.max(1);
    let (stop_tx, stop_rx) = watch::channel(false);
    let start = Instant::now();
    let plan = Arc::new(Plan {
        client: client.clone(),
        request,
        assertions,
        options: options.clone(),
        next: AtomicU64::new(0),
        start,
        counters,
    });
    let workers: Vec<_> = (0..concurrency)
        .map(|_| tokio::spawn(worker(plan.clone(), stop_rx.clone())))
        .collect();
    let all = futures_util::future::join_all(workers);
    tokio::pin!(all);
    let deadline = async {
        match options.duration {
            Some(d) => tokio::time::sleep_until((start + d).into()).await,
            None => std::future::pending().await,
        }
    };
    let (end, results) = tokio::select! {
        results = &mut all => (End::Requests, results),
        () = deadline => {
            let _ = stop_tx.send(true);
            (End::Duration, all.await)
        }
        () = stop => {
            let _ = stop_tx.send(true);
            (End::Interrupted, all.await)
        }
    };
    let end_time = Instant::now();
    let mut stats = Stats::new();
    for r in results {
        match r {
            Ok(s) => stats.merge(s),
            // A worker panicked (a bug); its results are lost, which the report shows.
            Err(e) => stats.error(format!("internal error: {e}")),
        }
    }
    // An abandoned request ends the run at the stop, not at the last result.
    let elapsed = if stats.abandoned > 0 || end != End::Requests {
        end_time - start
    } else {
        stats.last.unwrap_or(end_time) - start
    };
    let responses = stats.latency.len();
    let duration_secs = elapsed.as_secs_f64();
    Report {
        end,
        concurrency,
        rate: options.rate,
        latency_correction: options.latency_correction,
        duration_secs,
        responses,
        errors: stats.errors,
        abandoned: stats.abandoned,
        requests_per_sec: if duration_secs > 0.0 {
            (responses + stats.errors) as f64 / duration_secs
        } else {
            0.0
        },
        latency: summarize(&stats.latency),
        wait: summarize(&stats.wait),
        buckets: buckets(&stats.latency),
        status_codes: stats.status_codes,
        error_kinds: stats.error_kinds,
        assertion_failures: stats.assertion_failures,
        failed_checks: stats.failed_checks,
        connections: stats.connections,
        bytes_sent: stats.bytes_sent,
        bytes_received: stats.bytes_received,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn opts(requests: Option<u64>, duration: Option<f64>) -> Options {
        Options {
            requests,
            duration: duration.map(Duration::from_secs_f64),
            ..Options::default()
        }
    }

    #[test]
    fn validates_options() {
        assert!(opts(Some(10), None).validate().is_ok());
        assert!(opts(None, Some(1.0)).validate().is_ok());
        assert!(opts(None, None).validate().is_err());
        assert!(opts(Some(0), None).validate().is_err());
        assert!(opts(None, Some(0.0)).validate().is_err());
        let mut o = opts(Some(1), None);
        o.concurrency = 0;
        assert!(o.validate().is_err());
        o.concurrency = 1;
        o.rate = Some(0.0);
        assert!(o.validate().is_err());
        o.rate = Some(f64::NAN);
        assert!(o.validate().is_err());
        o.rate = None;
        o.latency_correction = true;
        assert!(o.validate().unwrap_err().contains("rate"));
    }

    #[test]
    fn summarizes_and_buckets_latencies() {
        let mut h = histogram();
        for ms in 1..=100u64 {
            h.record(ms * 1000).unwrap();
        }
        let l = summarize(&h);
        assert!((l.min_ms - 1.0).abs() < 0.01);
        assert!((l.max_ms - 100.0).abs() < 0.1);
        assert!((l.p50_ms - 50.0).abs() < 0.1, "{l:?}");
        assert!((l.p99_ms - 99.0).abs() < 0.1, "{l:?}");
        let b = buckets(&h);
        assert_eq!(b.len(), BUCKETS);
        assert_eq!(b.iter().map(|b| b.count).sum::<u64>(), 100);
        assert!((b[9].upper_ms - 100.0).abs() < 0.1);
        assert!(b.iter().all(|b| (9..=11).contains(&b.count)), "{b:?}");

        // One outlier: nine bars up to the p99, the outlier in the tenth.
        let mut outlier = histogram();
        for ms in 1..=999u64 {
            outlier.record(1000 + ms).unwrap();
        }
        outlier.record(1_000_000).unwrap();
        let b = buckets(&outlier);
        assert_eq!(b.len(), BUCKETS);
        assert!((1..=11).contains(&b[9].count), "{b:?}");
        assert!(b[8].upper_ms < 2.1, "{b:?}");
        assert!((b[9].upper_ms - 1000.0).abs() < 1.0, "{b:?}");
        assert_eq!(b.iter().map(|b| b.count).sum::<u64>(), 1000);
        assert!(b[..9].iter().all(|b| b.count > 50), "{b:?}");

        let mut same = histogram();
        same.record(5000).unwrap();
        same.record(5000).unwrap();
        let one = buckets(&same);
        assert_eq!(one.len(), 1);
        assert_eq!(one[0].count, 2);
        assert!((one[0].upper_ms - 5.0).abs() < 0.01, "{one:?}");
        assert!(buckets(&histogram()).is_empty());
        assert_eq!(summarize(&histogram()), Latency::default());
    }

    #[test]
    fn caps_error_kinds() {
        let mut s = Stats::new();
        for i in 0..30 {
            s.error(format!("error {i}"));
        }
        s.error("error 3".into());
        assert_eq!(s.error_kinds.len(), MAX_ERROR_KINDS + 1);
        assert_eq!(s.error_kinds["other errors"], 10);
        assert_eq!(s.error_kinds["error 3"], 2);
        assert_eq!(s.errors, 31);
    }
}
