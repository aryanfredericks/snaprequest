//! End-to-end tests of `snapreq mock`.
#![allow(clippy::unwrap_used)] // test helpers outside #[test] fns

use std::io::{BufRead, BufReader};
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};

use http::Method;
use snapreq_core::{Client, Request, Response};

struct Server {
    child: Child,
    base: String,
    log: std::sync::mpsc::Receiver<String>,
}

impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn collection(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("snapreq-mock-cli-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    for (path, text) in [
        (
            "snapreq.toml",
            "format = 1\nname = \"Shop\"\n[vars]\nbase = \"http://localhost:1/api\"\n",
        ),
        (
            "users/get.toml",
            r#"url = "{{base}}/users/{{id}}"
[[examples]]
name = "ok"
body = '{"id": 1}'
[examples.headers]
X-Mock = "yes"

[[examples]]
name = "not-found"
status = 404
body = '{"error": "no such user"}'
"#,
        ),
        (
            "users/create.toml",
            "method = \"POST\"\nurl = \"{{base}}/users\"\n[[examples]]\nname = \"created\"\nstatus = 201\nbody = 'made'\n",
        ),
    ] {
        let p = dir.join(path);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, text).unwrap();
    }
    dir
}

/// Starts `snapreq mock` on a free port and waits for its route table.
fn start(dir: &std::path::Path, extra: &[&str]) -> Server {
    let mut child = Command::new(env!("CARGO_BIN_EXE_snapreq"))
        .arg("mock")
        .arg(dir)
        .args(["--bind", "127.0.0.1:0"])
        .args(extra)
        .env_remove("SNAPREQ_LOG")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let mut lines = BufReader::new(child.stderr.take().unwrap()).lines();
    let first = lines.next().unwrap().unwrap();
    let base = first
        .split_whitespace()
        .find(|w| w.starts_with("http://"))
        .unwrap_or_else(|| panic!("no address in {first:?}"))
        .to_owned();
    let (tx, log) = std::sync::mpsc::channel();
    let _ = tx.send(first);
    std::thread::spawn(move || {
        for line in lines.map_while(Result::ok) {
            if tx.send(line).is_err() {
                break;
            }
        }
    });
    Server { child, base, log }
}

async fn send(method: Method, url: String, headers: &[(&str, &str)]) -> Response {
    let mut req = Request::new(method, url);
    for (n, v) in headers {
        req = req.header(*n, *v);
    }
    Client::default().execute(&req).await.unwrap()
}

fn log_until(s: &Server, needle: &str) -> Vec<String> {
    let mut seen = Vec::new();
    while let Ok(line) = s.log.recv_timeout(std::time::Duration::from_secs(5)) {
        let done = line.contains(needle);
        seen.push(line);
        if done {
            return seen;
        }
    }
    panic!("{needle:?} not logged; saw {seen:?}");
}

#[tokio::test]
async fn serves_examples() {
    let dir = collection("serve");
    let s = start(&dir, &[]);
    let routes = log_until(&s, "users/get (");
    assert!(
        routes.iter().any(|l| l.contains("GET")
            && l.contains("/api/users/{{id}}")
            && l.contains("users/get (ok, not-found)")),
        "{routes:?}"
    );

    let r = send(Method::GET, format!("{}/api/users/42", s.base), &[]).await;
    assert_eq!(r.status, 200);
    assert_eq!(&r.body[..], b"{\"id\": 1}");
    assert_eq!(r.header("x-mock"), Some("yes"));
    assert_eq!(r.header("content-type"), Some("application/json"));
    assert_eq!(r.header("snapreq-example"), Some("users/get#ok"));
    log_until(&s, "GET /api/users/42 → 200 users/get#ok");

    let r = send(
        Method::GET,
        format!("{}/api/users/42", s.base),
        &[("Prefer", "example=not-found")],
    )
    .await;
    assert_eq!(r.status, 404);
    assert_eq!(&r.body[..], b"{\"error\": \"no such user\"}");

    let r = send(Method::POST, format!("{}/api/users", s.base), &[]).await;
    assert_eq!((r.status, &r.body[..]), (201, &b"made"[..]));

    let r = send(Method::HEAD, format!("{}/api/users/1", s.base), &[]).await;
    assert_eq!(r.status, 200);
    assert!(r.body.is_empty());

    let r = send(Method::DELETE, format!("{}/api/users", s.base), &[]).await;
    assert_eq!(r.status, 405);
    assert_eq!(r.header("allow"), Some("POST"));

    let r = send(Method::GET, format!("{}/nothing", s.base), &[]).await;
    assert_eq!(r.status, 404);
    let doc: serde_json::Value = serde_json::from_slice(&r.body).unwrap();
    assert!(doc["error"].as_str().unwrap().contains("GET /nothing"));
    // No CORS unless asked for.
    assert_eq!(r.header("access-control-allow-origin"), None);
    drop(s);
    let _ = std::fs::remove_dir_all(&dir);
}

#[tokio::test]
async fn cors_and_quiet() {
    let dir = collection("cors");
    let s = start(&dir, &["--cors", "-q"]);
    log_until(&s, "users/get (");
    let r = send(
        Method::OPTIONS,
        format!("{}/api/users", s.base),
        &[
            ("Origin", "http://app.test"),
            ("Access-Control-Request-Method", "POST"),
            ("Access-Control-Request-Headers", "content-type"),
        ],
    )
    .await;
    assert_eq!(r.status, 204);
    assert_eq!(r.header("access-control-allow-origin"), Some("*"));
    assert_eq!(
        r.header("access-control-allow-headers"),
        Some("content-type")
    );
    let r = send(Method::GET, format!("{}/api/users/1", s.base), &[]).await;
    assert_eq!(r.header("access-control-allow-origin"), Some("*"));
    // -q: nothing is logged per request.
    assert!(
        s.log
            .recv_timeout(std::time::Duration::from_millis(300))
            .is_err()
    );
    drop(s);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn bad_arguments() {
    let o = Command::new(env!("CARGO_BIN_EXE_snapreq"))
        .args(["mock", "/definitely/not/here"])
        .output()
        .unwrap();
    assert_eq!(o.status.code(), Some(3));
    let dir = collection("bad");
    let o = Command::new(env!("CARGO_BIN_EXE_snapreq"))
        .arg("mock")
        .arg(&dir)
        .args(["--bind", "nonsense"])
        .output()
        .unwrap();
    assert_eq!(o.status.code(), Some(3));
    let o = Command::new(env!("CARGO_BIN_EXE_snapreq"))
        .arg("mock")
        .arg(&dir)
        .args(["-e", "nope"])
        .output()
        .unwrap();
    assert_eq!(o.status.code(), Some(3));
    let _ = std::fs::remove_dir_all(&dir);
}
