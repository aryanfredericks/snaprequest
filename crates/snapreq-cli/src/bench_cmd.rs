//! `snapreq bench`: a load test of one request (PLAN P10.5, ADR-037).

use std::io::{self, IsTerminal, Write};
use std::sync::Arc;
use std::time::{Duration, Instant};

use anstyle::{AnsiColor, Style};
use snapreq_test::bench::{self, Counters, End, Latency, Options, Report};

use crate::cli::{BenchArgs, ColorArg, FormatArg};
use crate::collection_cmd::{self, Target};
use crate::exit;

const BOLD: Style = Style::new().bold();
const DIM: Style = Style::new().dimmed();
const OK: Style = AnsiColor::Green.on_default();
const WARN: Style = AnsiColor::Yellow.on_default();
const BAD: Style = AnsiColor::Red.on_default().bold();

/// Requests sent when neither `-n` nor `--duration` is given.
const DEFAULT_REQUESTS: u64 = 200;
/// Width of the longest distribution bar.
const BAR_WIDTH: u64 = 40;

fn options(args: &BenchArgs) -> Result<Options, String> {
    let duration = match args.duration {
        Some(s) if !(s.is_finite() && s > 0.0) => {
            return Err("--duration must be a number of seconds above 0".into());
        }
        Some(s) => Some(Duration::from_secs_f64(s)),
        None => None,
    };
    let options = Options {
        concurrency: args.concurrency,
        requests: args
            .requests
            .or(duration.is_none().then_some(DEFAULT_REQUESTS)),
        duration,
        rate: args.rate,
        latency_correction: args.latency_correction,
    };
    options.validate()?;
    Ok(options)
}

pub(crate) async fn run(args: &BenchArgs) -> u8 {
    let r = &args.request;
    let json = r.format == FormatArg::Json;
    let invalid = |message: String| {
        if json {
            crate::emit_json(&crate::json_out::invalid_arguments(&message));
        } else {
            eprintln!("error: {message}");
        }
        exit::INVALID_REQUEST
    };
    if r.export.is_some() || r.print.is_some() || r.output.is_some() || r.verbose > 0 {
        return invalid(
            "--export, --print, --output and -v do not apply to `snapreq bench`".into(),
        );
    }
    let options = match options(args) {
        Ok(o) => o,
        Err(e) => return invalid(e),
    };
    let built = collection_cmd::resolve_target(r).and_then(|target| match target {
        Target::Url => crate::send::build_request(r).map(|req| (req, Default::default())),
        Target::Collection { root, key } => {
            collection_cmd::build(&root, &key, r).map(|b| (b.0, b.1))
        }
    });
    let (mut request, checks) = match built {
        Ok(b) => b,
        Err(e) => return invalid(e.to_string()),
    };
    let assertions = match snapreq_test::Assertions::compile(&checks) {
        Ok(a) => a,
        Err(e) => return invalid(e),
    };
    if crate::send::needs_password_prompt(r)
        && io::stdin().is_terminal()
        && let Some((username, password)) = crate::prompt_target(&mut request.auth)
    {
        match rpassword::prompt_password(format!("Password for `{username}`: ")) {
            Ok(p) => *password = p,
            Err(e) => return invalid(format!("cannot read the password: {e}")),
        }
    }
    let url = match request.effective_url() {
        Ok(u) => u,
        Err(e) => return invalid(e.to_string()),
    };
    let target = format!(
        "{} {}",
        request.method,
        snapreq_test::report::hide_url(&request, url.as_str())
    );
    let secrets = request.secrets();
    let color = match r.color {
        ColorArg::Auto => anstream::ColorChoice::Auto,
        ColorArg::Always => anstream::ColorChoice::Always,
        ColorArg::Never => anstream::ColorChoice::Never,
    };

    // Enough idle connections for every worker to keep its own.
    let concurrency = options.concurrency;
    let client = crate::client_with(|c| c.pool_max_idle_per_host = concurrency);
    let counters = Arc::new(Counters::default());
    let progress = (!json && io::stderr().is_terminal()).then(|| {
        let counters = counters.clone();
        let total = options.requests;
        tokio::spawn(async move {
            let start = Instant::now();
            let mut tick = tokio::time::interval(Duration::from_millis(250));
            loop {
                tick.tick().await;
                let done = counters.done();
                let errors = counters.errors.load(std::sync::atomic::Ordering::Relaxed);
                let secs = start.elapsed().as_secs_f64();
                let of = total.map(|t| format!("/{t}")).unwrap_or_default();
                eprint!(
                    "\r\x1b[2K{done}{of} requests, {:.0} req/s, {errors} errors, {secs:.1} s",
                    done as f64 / secs.max(0.001)
                );
            }
        })
    });
    if !json {
        let load = match options.rate {
            Some(rate) => format!("at {} req/s", trim(rate)),
            None => "as fast as possible".into(),
        };
        let amount = match (options.requests, options.duration) {
            (Some(n), Some(d)) => format!("{n} requests within {} s", trim(d.as_secs_f64())),
            (Some(n), None) => format!("{n} requests"),
            (None, Some(d)) => format!("{} s", trim(d.as_secs_f64())),
            (None, None) => String::new(),
        };
        eprintln!("bench {target}: {amount}, {concurrency} workers, {load}");
    }

    let assertions = (!assertions.is_empty()).then_some(assertions);
    let stop = async {
        if tokio::signal::ctrl_c().await.is_err() {
            std::future::pending::<()>().await;
        }
    };
    let mut report = bench::run(&client, request, assertions, options, counters, stop).await;
    if let Some(p) = progress {
        p.abort();
        eprint!("\r\x1b[2K");
    }
    hide_secrets(&mut report, &secrets);

    if json {
        let mut doc = serde_json::to_value(&report).unwrap_or_default();
        doc["request"] = serde_json::json!(target);
        crate::emit_json(&doc);
    } else {
        let mut out = anstream::AutoStream::new(io::stdout().lock(), color);
        if let Err(e) = render(&mut out, &report)
            && e.kind() != io::ErrorKind::BrokenPipe
        {
            eprintln!("error: {e}");
            return exit::INTERNAL;
        }
    }
    exit_code(&report, r.fail)
}

/// Error messages and failed checks can echo credentials.
fn hide_secrets(report: &mut Report, secrets: &[String]) {
    let hide = |m: std::collections::BTreeMap<String, u64>| {
        let mut out = std::collections::BTreeMap::new();
        for (k, n) in m {
            *out.entry(snapreq_test::report::hide(&k, secrets))
                .or_insert(0) += n;
        }
        out
    };
    report.error_kinds = hide(std::mem::take(&mut report.error_kinds));
    report.failed_checks = hide(std::mem::take(&mut report.failed_checks));
}

fn exit_code(report: &Report, fail: bool) -> u8 {
    if report.assertion_failures > 0 {
        exit::ASSERTION_FAILED
    } else if report.responses == 0 && report.errors > 0 {
        exit::NETWORK
    } else if fail && (report.errors > 0 || report.http_errors() > 0) {
        exit::HTTP_ERROR
    } else {
        exit::OK
    }
}

/// `50`, `2.5`: a number without needless decimals.
fn trim(n: f64) -> String {
    let s = format!("{n:.3}");
    s.trim_end_matches('0').trim_end_matches('.').to_owned()
}

fn ms(v: f64) -> String {
    if v >= 100.0 {
        format!("{v:.0}")
    } else if v >= 10.0 {
        format!("{v:.1}")
    } else {
        format!("{v:.2}")
    }
}

fn latency_row(out: &mut dyn Write, name: &str, l: &Latency) -> io::Result<()> {
    write!(out, "  {name:<10}")?;
    for v in [
        l.min_ms, l.mean_ms, l.p50_ms, l.p90_ms, l.p95_ms, l.p99_ms, l.p999_ms, l.max_ms,
    ] {
        write!(out, "{:>9}", ms(v))?;
    }
    writeln!(out)
}

/// The text report.
pub(crate) fn render(out: &mut dyn Write, r: &Report) -> io::Result<()> {
    let why = match r.end {
        End::Requests => "all requests done",
        End::Duration => "duration reached",
        End::Interrupted => "interrupted",
    };
    writeln!(out, "{BOLD}Summary{BOLD:#}")?;
    writeln!(out, "  Duration     {:.2} s ({why})", r.duration_secs)?;
    let errors = if r.errors > 0 {
        format!("{BAD}{} errors{BAD:#}", r.errors)
    } else {
        "0 errors".into()
    };
    let abandoned = if r.abandoned > 0 {
        format!(", {} abandoned", r.abandoned)
    } else {
        String::new()
    };
    writeln!(
        out,
        "  Requests     {} responses, {errors}{abandoned}",
        r.responses
    )?;
    writeln!(out, "  Throughput   {:.1} req/s", r.requests_per_sec)?;
    writeln!(
        out,
        "  Transfer     {} sent, {} received",
        crate::output::human_bytes(r.bytes_sent),
        crate::output::human_bytes(r.bytes_received)
    )?;
    writeln!(out, "  Connections  {} opened", r.connections)?;

    if r.responses > 0 {
        writeln!(out)?;
        write!(out, "{BOLD}Latency (ms){BOLD:#}")?;
        for h in ["min", "mean", "p50", "p90", "p95", "p99", "p99.9", "max"] {
            write!(out, "{DIM}{h:>9}{DIM:#}")?;
        }
        writeln!(out)?;
        // Aligns with the 12-column title above.
        latency_row(out, "total", &r.latency)?;
        if r.wait != Latency::default() {
            latency_row(out, "wait", &r.wait)?;
        }
        if r.latency_correction {
            writeln!(
                out,
                "  {DIM}total is measured from when each request was due{DIM:#}"
            )?;
        }

        writeln!(out)?;
        writeln!(out, "{BOLD}Distribution{BOLD:#}")?;
        let most = r.buckets.iter().map(|b| b.count).max().unwrap_or(1).max(1);
        let width = r
            .buckets
            .iter()
            .map(|b| ms(b.upper_ms).len())
            .max()
            .unwrap_or(0);
        for b in &r.buckets {
            let len = (b.count * BAR_WIDTH).div_ceil(most) as usize;
            writeln!(
                out,
                "  ≤ {:>width$} ms  {OK}{}{OK:#} {}",
                ms(b.upper_ms),
                "█".repeat(len),
                b.count
            )?;
        }

        writeln!(out)?;
        writeln!(out, "{BOLD}Status codes{BOLD:#}")?;
        for (status, n) in &r.status_codes {
            let style = match status {
                200..=399 => OK,
                400..=499 => WARN,
                _ => BAD,
            };
            writeln!(out, "  {style}{status}{style:#}  {n}")?;
        }
    }
    if !r.error_kinds.is_empty() {
        writeln!(out)?;
        writeln!(out, "{BOLD}Errors{BOLD:#}")?;
        for (message, n) in &r.error_kinds {
            writeln!(out, "  {BAD}{n:>6}{BAD:#}  {message}")?;
        }
    }
    if !r.failed_checks.is_empty() {
        writeln!(out)?;
        writeln!(
            out,
            "{BOLD}Failed checks{BOLD:#} ({} of {} responses)",
            r.assertion_failures, r.responses
        )?;
        for (check, n) in &r.failed_checks {
            writeln!(out, "  {BAD}{n:>6}{BAD:#}  ✗ {check}")?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::Parser;

    fn bench_args(argv: &[&str]) -> BenchArgs {
        let mut full = vec!["snapreq", "bench"];
        full.extend_from_slice(argv);
        match crate::cli::Cli::try_parse_from(full).unwrap().command {
            crate::cli::Command::Bench(b) => b,
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn defaults_and_limits() {
        let o = options(&bench_args(&["http://a.test"])).unwrap();
        assert_eq!(o.requests, Some(200));
        assert_eq!(o.concurrency, 10);
        assert_eq!(o.duration, None);

        let o = options(&bench_args(&["http://a.test", "--duration", "2"])).unwrap();
        assert_eq!(o.requests, None);
        assert_eq!(o.duration, Some(Duration::from_secs(2)));

        let o = options(&bench_args(&[
            "http://a.test",
            "-n",
            "5",
            "-C",
            "2",
            "--rate",
            "10",
            "--latency-correction",
        ]))
        .unwrap();
        assert_eq!(
            (o.requests, o.concurrency, o.rate),
            (Some(5), 2, Some(10.0))
        );
        assert!(o.latency_correction);

        for bad in [
            &["http://a.test", "-C", "0"][..],
            &["http://a.test", "--duration=-1"],
            &["http://a.test", "--duration", "inf"],
            &["http://a.test", "--rate", "0"],
            &["http://a.test", "-n", "0"],
        ] {
            assert!(options(&bench_args(bad)).is_err(), "{bad:?}");
        }
        // --latency-correction needs --rate.
        let mut full = vec!["snapreq", "bench", "http://a.test", "--latency-correction"];
        assert!(crate::cli::Cli::try_parse_from(&full).is_err());
        full.extend(["--rate", "5"]);
        assert!(crate::cli::Cli::try_parse_from(&full).is_ok());
    }

    #[test]
    fn exit_codes() {
        let mut r = Report {
            end: End::Requests,
            concurrency: 1,
            rate: None,
            latency_correction: false,
            duration_secs: 1.0,
            responses: 2,
            errors: 0,
            abandoned: 0,
            requests_per_sec: 2.0,
            latency: Latency::default(),
            wait: Latency::default(),
            buckets: vec![],
            status_codes: [(200, 1), (503, 1)].into(),
            error_kinds: Default::default(),
            assertion_failures: 0,
            failed_checks: Default::default(),
            connections: 1,
            bytes_sent: 0,
            bytes_received: 0,
        };
        assert_eq!(exit_code(&r, false), exit::OK);
        assert_eq!(exit_code(&r, true), exit::HTTP_ERROR);
        r.assertion_failures = 1;
        assert_eq!(exit_code(&r, false), exit::ASSERTION_FAILED);
        r.assertion_failures = 0;
        r.responses = 0;
        r.errors = 3;
        assert_eq!(exit_code(&r, false), exit::NETWORK);
    }

    #[test]
    fn hides_secrets_in_errors_and_checks() {
        let mut r = Report {
            end: End::Requests,
            concurrency: 1,
            rate: None,
            latency_correction: false,
            duration_secs: 1.0,
            responses: 0,
            errors: 2,
            abandoned: 0,
            requests_per_sec: 2.0,
            latency: Latency::default(),
            wait: Latency::default(),
            buckets: vec![],
            status_codes: Default::default(),
            error_kinds: [
                ("bad token s3cret-1".to_owned(), 1),
                ("bad token s3cret-2".to_owned(), 1),
            ]
            .into(),
            assertion_failures: 0,
            failed_checks: [("header x equals s3cret-1".to_owned(), 4)].into(),
            connections: 0,
            bytes_sent: 0,
            bytes_received: 0,
        };
        hide_secrets(&mut r, &["s3cret-1".into(), "s3cret-2".into()]);
        let text = format!("{:?}{:?}", r.error_kinds, r.failed_checks);
        assert!(!text.contains("s3cret"), "{text}");
        assert_eq!(r.error_kinds.values().sum::<u64>(), 2);
    }

    #[test]
    fn formats_numbers() {
        assert_eq!(trim(50.0), "50");
        assert_eq!(trim(2.5), "2.5");
        assert_eq!(ms(0.123), "0.12");
        assert_eq!(ms(12.34), "12.3");
        assert_eq!(ms(1234.5), "1234");
    }
}
