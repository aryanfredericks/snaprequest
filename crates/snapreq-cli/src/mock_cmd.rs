//! `snapreq mock`: serve the `[[examples]]` of a collection (PLAN P10.6, ADR-038).

use std::convert::Infallible;
use std::net::SocketAddr;
use std::sync::Arc;

use bytes::Bytes;
use http_body_util::Full;
use hyper::body::Incoming as Body;
use hyper::service::service_fn;
use hyper::{Request, Response, StatusCode};
use hyper_util::rt::{TokioExecutor, TokioIo};
use serde_json::json;
use snapreq_collection::mock::{Answer, Incoming, Mock};
use snapreq_collection::{Collection, Environment};

use crate::cli::MockArgs;
use crate::collection_cmd;
use crate::exit;

/// Names the example that answered, `users/get#ok`.
const EXAMPLE_HEADER: &str = "snapreq-example";

#[derive(Debug)]
struct Shared {
    mock: Mock,
    cors: bool,
    quiet: bool,
}

pub(crate) async fn run(args: &MockArgs) -> u8 {
    let start = args.dir.clone().unwrap_or_else(|| ".".into());
    let Some(root) = collection_cmd::find_root(&start) else {
        eprintln!(
            "error: `{}` is not inside a collection (no snapreq.toml found)",
            start.display()
        );
        return exit::INVALID_REQUEST;
    };
    let (collection, warnings) = match Collection::load(&root) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("error: {e}");
            return exit::INVALID_REQUEST;
        }
    };
    for w in &warnings {
        eprintln!("warning: {w}");
    }
    let environment = match args
        .env
        .as_deref()
        .map(|e| Environment::load(&collection, e))
    {
        Some(Err(e)) => {
            eprintln!("error: {e}");
            return exit::INVALID_REQUEST;
        }
        Some(Ok(env)) => Some(env),
        None => None,
    };
    let (mock, warnings) = Mock::build(&collection, environment.as_ref());
    for w in &warnings {
        eprintln!("warning: {w}");
    }
    let addr: SocketAddr = match args.bind.parse() {
        Ok(a) => a,
        Err(_) => {
            eprintln!("error: --bind must be IP:PORT, such as 127.0.0.1:8080");
            return exit::INVALID_REQUEST;
        }
    };
    let listener = match tokio::net::TcpListener::bind(addr).await {
        Ok(l) => l,
        Err(e) => {
            eprintln!("error: cannot listen on {addr}: {e}");
            return exit::INTERNAL;
        }
    };
    let local = listener.local_addr().unwrap_or(addr);
    let n = mock.routes.len();
    eprintln!(
        "snapreq mock serving `{}` on http://{local} ({n} route{})",
        collection.file.name,
        if n == 1 { "" } else { "s" }
    );
    if mock.routes.is_empty() {
        eprintln!("  no request file has [[examples]] yet; see docs/FORMAT.md");
    }
    let width = mock
        .routes
        .iter()
        .map(|r| r.path().len())
        .max()
        .unwrap_or(0);
    for r in &mock.routes {
        let names: Vec<&str> = r.examples.iter().map(|e| e.name.as_str()).collect();
        eprintln!(
            "  {:<7}{:<width$}  {} ({})",
            r.method,
            r.path(),
            r.key,
            names.join(", ")
        );
    }

    let shared = Arc::new(Shared {
        mock,
        cors: args.cors,
        quiet: args.quiet,
    });
    let shutdown = tokio::signal::ctrl_c();
    tokio::pin!(shutdown);
    loop {
        let (tcp, peer) = tokio::select! {
            accepted = listener.accept() => match accepted {
                Ok(a) => a,
                Err(e) => {
                    tracing::warn!(error = %e, "accept failed");
                    continue;
                }
            },
            _ = &mut shutdown => break,
        };
        let _ = tcp.set_nodelay(true);
        let shared = shared.clone();
        tokio::spawn(async move {
            let svc = service_fn(move |req| {
                let shared = shared.clone();
                async move { Ok::<_, Infallible>(handle(&shared, req, peer).await) }
            });
            let _ = hyper_util::server::conn::auto::Builder::new(TokioExecutor::new())
                .serve_connection(TokioIo::new(tcp), svc)
                .await;
        });
    }
    eprintln!("snapreq mock stopped");
    exit::OK
}

fn json_response(status: StatusCode, doc: serde_json::Value) -> Response<Full<Bytes>> {
    let mut resp = Response::new(Full::new(Bytes::from(doc.to_string())));
    *resp.status_mut() = status;
    resp.headers_mut().insert(
        hyper::header::CONTENT_TYPE,
        hyper::header::HeaderValue::from_static("application/json"),
    );
    resp
}

async fn handle(shared: &Shared, req: Request<Body>, peer: SocketAddr) -> Response<Full<Bytes>> {
    let method = req.method().as_str().to_owned();
    let path = req.uri().path().to_owned();
    let headers: Vec<(String, String)> = req
        .headers()
        .iter()
        .map(|(n, v)| {
            (
                n.as_str().to_owned(),
                String::from_utf8_lossy(v.as_bytes()).into_owned(),
            )
        })
        .collect();
    let preflight = shared.cors
        && method == "OPTIONS"
        && req.headers().contains_key("access-control-request-method");
    let (mut resp, served) = if preflight {
        let mut resp = Response::new(Full::new(Bytes::new()));
        *resp.status_mut() = StatusCode::NO_CONTENT;
        let h = resp.headers_mut();
        h.insert(
            "access-control-allow-methods",
            hyper::header::HeaderValue::from_static("GET, POST, PUT, PATCH, DELETE, HEAD, OPTIONS"),
        );
        if let Some(asked) = req.headers().get("access-control-request-headers") {
            h.insert("access-control-allow-headers", asked.clone());
        }
        h.insert(
            "access-control-max-age",
            hyper::header::HeaderValue::from_static("600"),
        );
        (resp, "CORS preflight".to_owned())
    } else {
        let incoming = Incoming {
            method: &method,
            path: &path,
            query: req.uri().query(),
            headers: &headers,
        };
        answer(&shared.mock, &incoming).await
    };
    if shared.cors {
        resp.headers_mut().insert(
            "access-control-allow-origin",
            hyper::header::HeaderValue::from_static("*"),
        );
        resp.headers_mut().insert(
            "access-control-expose-headers",
            hyper::header::HeaderValue::from_static("*"),
        );
    }
    if method == "HEAD" {
        *resp.body_mut() = Full::new(Bytes::new());
    }
    if !shared.quiet {
        let target = match req.uri().query() {
            Some(q) => format!("{path}?{q}"),
            None => path,
        };
        eprintln!(
            "{peer} {method} {target} → {} {served}",
            resp.status().as_u16()
        );
    }
    resp
}

/// The response for `req` and what served it, for the log line.
async fn answer(mock: &Mock, req: &Incoming<'_>) -> (Response<Full<Bytes>>, String) {
    match mock.answer(req) {
        Answer::Example { route, example } => {
            if let Some(delay) = example.delay {
                tokio::time::sleep(delay).await;
            }
            let mut resp = Response::new(Full::new(Bytes::from(example.body.clone())));
            *resp.status_mut() =
                StatusCode::from_u16(example.status).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR);
            let label = format!("{}#{}", route.key, example.name);
            let h = resp.headers_mut();
            for (name, value) in &example.headers {
                // Validated when the collection was loaded.
                if let (Ok(n), Ok(v)) = (
                    hyper::header::HeaderName::from_bytes(name.as_bytes()),
                    hyper::header::HeaderValue::from_str(value),
                ) {
                    h.append(n, v);
                }
            }
            if let Ok(v) = hyper::header::HeaderValue::from_str(&label) {
                h.insert(EXAMPLE_HEADER, v);
            }
            (resp, label)
        }
        Answer::NoRoute => (
            json_response(
                StatusCode::NOT_FOUND,
                json!({ "error": format!("no request of the collection serves {} {}", req.method, req.path) }),
            ),
            "no route".into(),
        ),
        Answer::MethodNotAllowed { allowed } => {
            let mut resp = json_response(
                StatusCode::METHOD_NOT_ALLOWED,
                json!({ "error": format!("{} is not served for {}", req.method, req.path), "allowed": allowed }),
            );
            if let Ok(v) = hyper::header::HeaderValue::from_str(&allowed.join(", ")) {
                resp.headers_mut().insert(hyper::header::ALLOW, v);
            }
            (resp, "method not allowed".into())
        }
        Answer::NoExample { route, reason } => {
            let names: Vec<&str> = route.examples.iter().map(|e| e.name.as_str()).collect();
            (
                json_response(
                    StatusCode::NOT_FOUND,
                    json!({ "error": format!("{}: {reason}", route.key), "examples": names }),
                ),
                format!("{}: {reason}", route.key),
            )
        }
    }
}
