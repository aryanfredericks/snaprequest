//! Routes for `snapreq mock`: which saved example answers an incoming request (PLAN P10.6,
//! ADR-038).
//!
//! Every HTTP request file with `[[examples]]` becomes a route: its method and the path of its
//! URL. A placeholder at the very start of the URL (`{{base}}/users`) is resolved with the
//! collection's variables, so a base URL with a path prefix (`http://host/api`) keeps the prefix;
//! placeholders in the path (`/users/{{id}}`) match any text within one segment. The query string
//! of the URL is ignored.
//!
//! Choosing a route: the method must match (HEAD also matches GET routes), then the route with
//! the most literal segments wins, then the one with fewer placeholders, then file order.
//! Choosing an example of the route: `Prefer: example=NAME`, else `Prefer: code=NNN`, else the
//! first example whose `[examples.match]` conditions hold, else the first example without
//! conditions.

use std::collections::HashSet;
use std::path::Path;
use std::time::Duration;

use crate::files::{ExampleSpec, RequestKind};
use crate::interp::Interpolator;
use crate::kv::KeyValues;
use crate::load::Collection;
use crate::vars::{Environment, Scopes, Variables};

/// One part of a path segment template.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Part {
    Literal(String),
    /// A placeholder, by name.
    Var(String),
}

/// A path segment template: `users`, `{{id}}`, `{{id}}.json`.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Segment(Vec<Part>);

impl Segment {
    fn parse(text: &str) -> Self {
        let mut parts = Vec::new();
        let mut rest = text;
        while let Some(start) = rest.find("{{") {
            let Some(len) = rest[start + 2..].find("}}") else {
                break;
            };
            if start > 0 {
                parts.push(Part::Literal(percent_decode(&rest[..start])));
            }
            let name = rest[start + 2..start + 2 + len].trim().to_owned();
            // Two placeholders in a row cannot be told apart: they act as one.
            if !matches!(parts.last(), Some(Part::Var(_))) {
                parts.push(Part::Var(name));
            }
            rest = &rest[start + 2 + len + 2..];
        }
        if !rest.is_empty() {
            parts.push(Part::Literal(percent_decode(rest)));
        }
        Self(parts)
    }

    fn is_literal(&self) -> bool {
        self.0.iter().all(|p| matches!(p, Part::Literal(_)))
    }

    fn vars(&self) -> usize {
        self.0.iter().filter(|p| matches!(p, Part::Var(_))).count()
    }

    /// Matches one decoded path segment; pushes the placeholder values.
    fn matches(&self, value: &str, captured: &mut Vec<(String, String)>) -> bool {
        let mut rest = value;
        let mut pending: Option<&str> = None;
        for part in &self.0 {
            match part {
                Part::Var(name) => pending = Some(name),
                Part::Literal(lit) => match pending.take() {
                    None => match rest.strip_prefix(lit.as_str()) {
                        Some(r) => rest = r,
                        None => return false,
                    },
                    Some(name) => {
                        // The placeholder takes at least one character, up to the literal.
                        let Some(pos) = rest.get(1..).and_then(|r| r.find(lit.as_str())) else {
                            return false;
                        };
                        captured.push((name.to_owned(), rest[..pos + 1].to_owned()));
                        rest = &rest[pos + 1 + lit.len()..];
                    }
                },
            }
        }
        match pending {
            Some(name) if !rest.is_empty() => {
                captured.push((name.to_owned(), rest.to_owned()));
                true
            }
            Some(_) => false,
            None => rest.is_empty(),
        }
    }

    fn display(&self) -> String {
        self.0
            .iter()
            .map(|p| match p {
                Part::Literal(l) => l.clone(),
                Part::Var(v) => format!("{{{{{v}}}}}"),
            })
            .collect()
    }
}

/// `%XX` sequences decoded; invalid ones and invalid UTF-8 are kept as written.
fn percent_decode(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%'
            && let Some(hex) = text.get(i + 1..i + 3)
            && let Ok(b) = u8::from_str_radix(hex, 16)
        {
            out.push(b);
            i += 3;
            continue;
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8(out).unwrap_or_else(|_| text.to_owned())
}

fn segments(path: &str) -> Vec<&str> {
    path.split('/').filter(|s| !s.is_empty()).collect()
}

/// An example, ready to send.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Example {
    pub name: String,
    pub status: u16,
    pub headers: Vec<(String, String)>,
    pub body: Vec<u8>,
    pub delay: Option<Duration>,
    path: Vec<(String, String)>,
    query: Vec<(String, String)>,
    match_headers: Vec<(String, String)>,
}

fn enabled(kv: &KeyValues) -> Vec<(String, String)> {
    kv.0.iter()
        .filter(|k| k.enabled)
        .map(|k| (k.name.clone(), k.value.clone()))
        .collect()
}

impl Example {
    fn conditional(&self) -> bool {
        !(self.path.is_empty() && self.query.is_empty() && self.match_headers.is_empty())
    }

    fn holds(&self, req: &Incoming<'_>, captured: &[(String, String)]) -> bool {
        let query = req.query_pairs();
        self.path
            .iter()
            .all(|(k, v)| captured.iter().any(|(n, c)| n == k && c == v))
            && self
                .query
                .iter()
                .all(|(k, v)| query.iter().any(|(n, q)| n == k && q == v))
            && self.match_headers.iter().all(|(k, v)| {
                req.headers
                    .iter()
                    .any(|(n, h)| n.eq_ignore_ascii_case(k) && h == v)
            })
    }
}

/// A request file with examples.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Route {
    /// Upper-case method.
    pub method: String,
    /// Request key, `users/get`.
    pub key: String,
    segments: Vec<Segment>,
    pub examples: Vec<Example>,
}

impl Route {
    /// The path template, `/api/users/{{id}}`.
    pub fn path(&self) -> String {
        if self.segments.is_empty() {
            return "/".into();
        }
        self.segments
            .iter()
            .map(|s| format!("/{}", s.display()))
            .collect()
    }

    fn matches(&self, path: &[String]) -> Option<Vec<(String, String)>> {
        if path.len() != self.segments.len() {
            return None;
        }
        let mut captured = Vec::new();
        self.segments
            .iter()
            .zip(path)
            .all(|(s, v)| s.matches(v, &mut captured))
            .then_some(captured)
    }

    /// Higher is more specific.
    fn rank(&self) -> (usize, std::cmp::Reverse<usize>) {
        (
            self.segments.iter().filter(|s| s.is_literal()).count(),
            std::cmp::Reverse(self.segments.iter().map(Segment::vars).sum()),
        )
    }
}

/// An incoming request, as the mock server sees it.
#[derive(Debug, Clone, Copy)]
pub struct Incoming<'a> {
    pub method: &'a str,
    /// Path as received (percent-encoded), without the query.
    pub path: &'a str,
    pub query: Option<&'a str>,
    pub headers: &'a [(String, String)],
}

impl Incoming<'_> {
    fn query_pairs(&self) -> Vec<(String, String)> {
        self.query
            .unwrap_or_default()
            .split('&')
            .filter(|p| !p.is_empty())
            .map(|p| {
                let (k, v) = p.split_once('=').unwrap_or((p, ""));
                let plus = |s: &str| percent_decode(&s.replace('+', " "));
                (plus(k), plus(v))
            })
            .collect()
    }

    fn header(&self, name: &str) -> impl Iterator<Item = &str> {
        self.headers
            .iter()
            .filter(move |(n, _)| n.eq_ignore_ascii_case(name))
            .map(|(_, v)| v.as_str())
    }

    /// `Prefer: example=NAME` and `Prefer: code=NNN` (RFC 7240 preferences, as Prism uses them).
    fn preference(&self, key: &str) -> Option<String> {
        self.header("prefer")
            .flat_map(|v| v.split([',', ';']))
            .filter_map(|p| p.trim().split_once('='))
            .find(|(k, _)| k.trim().eq_ignore_ascii_case(key))
            .map(|(_, v)| v.trim().trim_matches('"').to_owned())
    }
}

/// What the mock answers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Answer<'a> {
    Example {
        route: &'a Route,
        example: &'a Example,
    },
    /// No route has this path.
    NoRoute,
    /// Routes have this path, but not this method.
    MethodNotAllowed { allowed: &'a [String] },
    /// The route has no example for this request (none matched, or `Prefer` named a missing
    /// one).
    NoExample { route: &'a Route, reason: &'a str },
}

/// Every route of a collection.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Mock {
    pub routes: Vec<Route>,
    /// Methods by path pattern, for 405 answers; built with the routes.
    allowed: Vec<(Vec<Segment>, Vec<String>)>,
}

const NO_MATCH: &str = "no example matches the request";
const NO_SUCH_EXAMPLE: &str = "no example has the name or status given in `Prefer`";

impl Mock {
    /// Builds the routes of `collection`. Problems (unreadable body files, unresolvable base
    /// URLs) are returned as warnings and the route is skipped or kept without its prefix.
    pub fn build(
        collection: &Collection,
        environment: Option<&Environment>,
    ) -> (Self, Vec<String>) {
        let mut routes = Vec::new();
        let mut warnings = Vec::new();
        for (key, item) in collection.requests() {
            let file = &item.file;
            if file.examples.is_empty() || file.kind() != RequestKind::Http {
                continue;
            }
            let scopes = Scopes::for_request(
                collection,
                &key,
                environment,
                &Variables::default(),
                &Variables::default(),
            );
            let (path, warning) = url_path(&file.url, &scopes);
            if let Some(w) = warning {
                warnings.push(format!("{key}: {w}"));
            }
            let dir = collection
                .root
                .join(&item.path)
                .parent()
                .map(Path::to_path_buf)
                .unwrap_or_else(|| collection.root.clone());
            let mut examples = Vec::new();
            for e in &file.examples {
                match example(e, &dir) {
                    Ok(x) => examples.push(x),
                    Err(w) => warnings.push(format!("{key}: example `{}`: {w}", e.name)),
                }
            }
            if examples.is_empty() {
                continue;
            }
            routes.push(Route {
                method: file.method().to_ascii_uppercase(),
                key,
                segments: segments(&path).into_iter().map(Segment::parse).collect(),
                examples,
            });
        }
        let mut mock = Self {
            routes,
            allowed: Vec::new(),
        };
        let mut seen = HashSet::new();
        for r in &mock.routes {
            if !seen.insert((r.method.clone(), r.path())) {
                warnings.push(format!(
                    "{}: {} {} is also served by an earlier request; it is never used",
                    r.key,
                    r.method,
                    r.path()
                ));
            }
            match mock.allowed.iter_mut().find(|(s, _)| *s == r.segments) {
                Some((_, methods)) if !methods.contains(&r.method) => {
                    methods.push(r.method.clone())
                }
                Some(_) => {}
                None => mock
                    .allowed
                    .push((r.segments.clone(), vec![r.method.clone()])),
            }
        }
        (mock, warnings)
    }

    /// The answer to `req`.
    pub fn answer(&self, req: &Incoming<'_>) -> Answer<'_> {
        let path: Vec<String> = segments(req.path).into_iter().map(percent_decode).collect();
        let method = req.method.to_ascii_uppercase();
        let candidates = |m: &str| {
            self.routes
                .iter()
                .enumerate()
                .filter(|(_, r)| r.method == m)
                .filter_map(|(i, r)| r.matches(&path).map(|c| (i, r, c)))
                // Highest rank first, then file order.
                .max_by(|a, b| a.1.rank().cmp(&b.1.rank()).then(b.0.cmp(&a.0)))
        };
        let found =
            candidates(&method).or_else(|| (method == "HEAD").then(|| candidates("GET")).flatten());
        let Some((_, route, captured)) = found else {
            let mut allowed: Option<&[String]> = None;
            for (segs, methods) in &self.allowed {
                let probe = Route {
                    method: String::new(),
                    key: String::new(),
                    segments: segs.clone(),
                    examples: Vec::new(),
                };
                if probe.matches(&path).is_some() {
                    allowed = Some(methods);
                    break;
                }
            }
            return match allowed {
                Some(allowed) => Answer::MethodNotAllowed { allowed },
                None => Answer::NoRoute,
            };
        };
        fn pick<'a>(route: &'a Route, example: Option<&'a Example>, reason: &'a str) -> Answer<'a> {
            match example {
                Some(example) => Answer::Example { route, example },
                None => Answer::NoExample { route, reason },
            }
        }
        if let Some(name) = req.preference("example") {
            return pick(
                route,
                route.examples.iter().find(|e| e.name == name),
                NO_SUCH_EXAMPLE,
            );
        }
        if let Some(code) = req.preference("code") {
            return pick(
                route,
                route.examples.iter().find(|e| e.status.to_string() == code),
                NO_SUCH_EXAMPLE,
            );
        }
        let conditional = route
            .examples
            .iter()
            .find(|e| e.conditional() && e.holds(req, &captured));
        pick(
            route,
            conditional.or_else(|| route.examples.iter().find(|e| !e.conditional())),
            NO_MATCH,
        )
    }
}

fn example(e: &ExampleSpec, dir: &Path) -> Result<Example, String> {
    let body = match (&e.body, &e.body_file) {
        (Some(b), _) => b.clone().into_bytes(),
        (None, Some(f)) => {
            let path = dir.join(f);
            std::fs::read(&path)
                .map_err(|err| format!("cannot read `{}`: {err}", path.display()))?
        }
        (None, None) => Vec::new(),
    };
    let mut headers = enabled(&e.headers);
    if !body.is_empty()
        && !headers
            .iter()
            .any(|(n, _)| n.eq_ignore_ascii_case("content-type"))
    {
        let guessed = match &e.body_file {
            Some(f) => guess_type(f),
            None if serde_json::from_slice::<serde_json::Value>(&body).is_ok() => {
                "application/json"
            }
            None => "text/plain; charset=utf-8",
        };
        headers.push(("Content-Type".into(), guessed.into()));
    }
    Ok(Example {
        name: e.name.clone(),
        status: e.status(),
        headers,
        body,
        delay: e.delay_ms.map(Duration::from_millis),
        path: enabled(&e.matches.path),
        query: enabled(&e.matches.query),
        match_headers: enabled(&e.matches.headers),
    })
}

fn guess_type(path: &Path) -> &'static str {
    match path
        .extension()
        .and_then(|e| e.to_str())
        .map(str::to_ascii_lowercase)
        .as_deref()
    {
        Some("json") => "application/json",
        Some("xml") => "application/xml",
        Some("html" | "htm") => "text/html; charset=utf-8",
        Some("txt") => "text/plain; charset=utf-8",
        Some("csv") => "text/csv",
        Some("js") => "text/javascript",
        Some("css") => "text/css",
        Some("png") => "image/png",
        Some("jpg" | "jpeg") => "image/jpeg",
        Some("gif") => "image/gif",
        Some("svg") => "image/svg+xml",
        Some("pdf") => "application/pdf",
        _ => "application/octet-stream",
    }
}

/// The path part of a URL template, and a warning when its base could not be resolved.
fn url_path(url: &str, scopes: &Scopes) -> (String, Option<String>) {
    let url = url.split(['?', '#']).next().unwrap_or_default();
    let mut warning = None;
    let (resolved, rest) = match url.strip_prefix("{{") {
        Some(after) => match after.find("}}") {
            Some(end) => {
                let placeholder = &url[..end + 4];
                let rest = &url[end + 4..];
                match Interpolator::new(scopes).interpolate(placeholder) {
                    Ok(base) => (base, rest),
                    Err(e) => {
                        warning =
                            Some(format!("{e}; the route is the URL's path without the base"));
                        (String::new(), rest)
                    }
                }
            }
            None => (String::new(), url),
        },
        None => (String::new(), url),
    };
    // The origin is in the resolved base or at the start of the URL itself.
    let full = format!("{resolved}{rest}");
    let without_scheme = match full.find("://") {
        Some(i) => &full[i + 3..],
        None => full.as_str(),
    };
    let path = if resolved.is_empty() && !url.contains("://") && url.starts_with('/') {
        without_scheme.to_owned()
    } else {
        match without_scheme.find('/') {
            Some(i) => without_scheme[i..].to_owned(),
            None => "/".into(),
        }
    };
    (path, warning)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn seg(t: &str, v: &str) -> Option<Vec<(String, String)>> {
        let mut c = Vec::new();
        Segment::parse(t).matches(v, &mut c).then_some(c)
    }

    #[test]
    fn segments_match_placeholders() {
        assert_eq!(seg("users", "users"), Some(vec![]));
        assert_eq!(seg("users", "user"), None);
        assert_eq!(seg("{{id}}", "7"), Some(vec![("id".into(), "7".into())]));
        assert_eq!(seg("{{id}}", ""), None);
        assert_eq!(
            seg("{{id}}.json", "7.json"),
            Some(vec![("id".into(), "7".into())])
        );
        assert_eq!(seg("{{id}}.json", ".json"), None);
        assert_eq!(
            seg("v{{major}}.{{minor}}", "v1.2"),
            Some(vec![
                ("major".into(), "1".into()),
                ("minor".into(), "2".into())
            ])
        );
        assert_eq!(
            seg("{{ a }}{{b}}", "xy"),
            Some(vec![("a".into(), "xy".into())])
        );
        assert_eq!(Segment::parse("{{id}}.json").display(), "{{id}}.json");
    }

    #[test]
    fn url_paths() {
        let mut scopes = Scopes::runtime_only();
        scopes.set_runtime("base", "http://localhost:8080/api/v1/");
        scopes.set_runtime("host", "http://{{h}}");
        scopes.set_runtime("h", "x.test");
        let p = |u: &str| url_path(u, &scopes);
        assert_eq!(p("{{base}}/users/{{id}}?x=1").0, "/api/v1//users/{{id}}");
        assert_eq!(p("{{host}}/a").0, "/a");
        assert_eq!(p("https://api.test/a/{{id}}#f").0, "/a/{{id}}");
        assert_eq!(p("https://api.test").0, "/");
        assert_eq!(p("localhost:9000/x").0, "/x");
        assert_eq!(p("/plain/path").0, "/plain/path");
        let (path, warning) = p("{{missing}}/users");
        assert_eq!(path, "/users");
        assert!(warning.unwrap().contains("missing"));
    }

    #[test]
    fn decodes_percent_sequences() {
        assert_eq!(percent_decode("a%20b"), "a b");
        assert_eq!(percent_decode("100%"), "100%");
        assert_eq!(percent_decode("%zz"), "%zz");
        assert_eq!(percent_decode("%ff"), "%ff");
    }
}
