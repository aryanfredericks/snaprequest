//! `[[examples]]` in request files and the routes `snapreq mock` builds from them.
#![allow(clippy::unwrap_used)] // test helpers outside #[test] fns

use std::path::PathBuf;

use snapreq_collection::mock::{Answer, Incoming, Mock};
use snapreq_collection::{Collection, Environment, RequestFile};

fn collection(tag: &str, files: &[(&str, &str)]) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("snapreq-mock-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    for (path, text) in files {
        let p = dir.join(path);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, text).unwrap();
    }
    dir
}

const SHOP: &[(&str, &str)] = &[
    (
        "snapreq.toml",
        "format = 1\nname = \"Shop\"\n[vars]\nbase = \"http://localhost:8080/api\"\nid = \"1\"\n",
    ),
    (
        "environments/prod.toml",
        "base = \"https://shop.test/v2\"\n",
    ),
    (
        "users/get.toml",
        r#"url = "{{base}}/users/{{id}}?expand=true"

[[examples]]
name = "ok"
body = '{"id": 1, "name": "Ada"}'

[[examples]]
name = "admin"
body = '{"id": 7, "role": "admin"}'
[examples.match]
path = { id = "7" }

[[examples]]
name = "missing"
status = 404
body = "no such user"
delay_ms = 5
[examples.headers]
X-Reason = "gone"
"#,
    ),
    (
        "users/me.toml",
        r#"url = "{{base}}/users/me"
[[examples]]
name = "me"
body_file = "me.json"

[[examples]]
name = "german"
body = "Hallo"
[examples.match]
query = { lang = "de" }
headers = { "X-Tenant" = "acme" }
"#,
    ),
    ("users/me.json", "{\"me\": true}"),
    (
        "users/create.toml",
        "method = \"POST\"\nurl = \"{{base}}/users\"\n[[examples]]\nname = \"created\"\nstatus = 201\n",
    ),
    ("users/list.toml", "url = \"{{base}}/users\"\n"),
    (
        "broken.toml",
        "url = \"{{base}}/broken\"\n[[examples]]\nname = \"x\"\nbody_file = \"nope.json\"\n",
    ),
    (
        "zz-dupe.toml",
        "url = \"{{base}}/users/me\"\n[[examples]]\nname = \"never\"\n",
    ),
];

fn ask<'a>(mock: &'a Mock, method: &str, target: &str, headers: &[(String, String)]) -> Answer<'a> {
    let (path, query) = match target.split_once('?') {
        Some((p, q)) => (p, Some(q)),
        None => (target, None),
    };
    mock.answer(&Incoming {
        method,
        path,
        query,
        headers,
    })
}

fn example_name(a: Answer<'_>) -> String {
    match a {
        Answer::Example { route, example } => format!("{}#{}", route.key, example.name),
        other => format!("{other:?}"),
    }
}

#[test]
fn routes_and_examples() {
    let dir = collection("routes", SHOP);
    let (c, _) = Collection::load(&dir).unwrap();
    let (mock, warnings) = Mock::build(&c, None);
    let mut routes: Vec<String> = mock
        .routes
        .iter()
        .map(|r| format!("{} {} {}", r.method, r.path(), r.key))
        .collect();
    routes.sort();
    assert_eq!(
        routes,
        [
            "GET /api/users/me users/me",
            "GET /api/users/me zz-dupe",
            "GET /api/users/{{id}} users/get",
            "POST /api/users users/create",
        ]
    );
    assert_eq!(warnings.len(), 2, "{warnings:?}");
    assert!(
        warnings
            .iter()
            .any(|w| w.starts_with("broken: example `x`: cannot read"))
    );
    assert!(warnings.iter().any(|w| w.contains("never used")));

    let none: &[(String, String)] = &[];
    let n = |m: &str, t: &str| example_name(ask(&mock, m, t, none));
    // Placeholders match one segment; literal segments win; the query of the URL is ignored.
    assert_eq!(n("GET", "/api/users/3"), "users/get#ok");
    assert_eq!(n("GET", "/api/users/7"), "users/get#admin");
    assert_eq!(n("GET", "/api/users/me"), "users/me#me");
    assert_eq!(n("GET", "/api/users/me/"), "users/me#me");
    assert_eq!(n("HEAD", "/api/users/3"), "users/get#ok");
    assert_eq!(n("POST", "/api/users"), "users/create#created");
    assert_eq!(n("GET", "/api/users/3/orders"), "NoRoute");
    assert_eq!(n("GET", "/users/3"), "NoRoute");
    assert!(matches!(
        ask(&mock, "DELETE", "/api/users", none),
        Answer::MethodNotAllowed { allowed } if allowed == ["POST"]
    ));

    // Conditions on the query and headers.
    let tenant = [("x-tenant".to_owned(), "acme".to_owned())];
    assert_eq!(
        example_name(ask(&mock, "GET", "/api/users/me?lang=de", &tenant)),
        "users/me#german"
    );
    assert_eq!(
        example_name(ask(&mock, "GET", "/api/users/me?lang=de", none)),
        "users/me#me"
    );

    // Prefer picks by name or status.
    let prefer = |v: &str| [("Prefer".to_owned(), v.to_owned())];
    assert_eq!(
        example_name(ask(
            &mock,
            "GET",
            "/api/users/3",
            &prefer("example=missing")
        )),
        "users/get#missing"
    );
    assert_eq!(
        example_name(ask(
            &mock,
            "GET",
            "/api/users/3",
            &prefer("respond-async, code=404")
        )),
        "users/get#missing"
    );
    assert!(matches!(
        ask(&mock, "GET", "/api/users/3", &prefer("example=nope")),
        Answer::NoExample { .. }
    ));

    // What is sent.
    let Answer::Example { example, .. } =
        ask(&mock, "GET", "/api/users/3", &prefer("example=missing"))
    else {
        panic!()
    };
    assert_eq!(example.status, 404);
    assert_eq!(example.body, b"no such user");
    assert_eq!(example.delay, Some(std::time::Duration::from_millis(5)));
    assert_eq!(
        example.headers,
        [
            ("X-Reason".to_owned(), "gone".to_owned()),
            (
                "Content-Type".to_owned(),
                "text/plain; charset=utf-8".to_owned()
            )
        ]
    );
    let Answer::Example { example, .. } = ask(&mock, "GET", "/api/users/me", none) else {
        panic!()
    };
    assert_eq!(example.body, b"{\"me\": true}");
    assert_eq!(
        example.headers,
        [("Content-Type".to_owned(), "application/json".to_owned())]
    );
    let Answer::Example { example, .. } = ask(&mock, "POST", "/api/users", none) else {
        panic!()
    };
    assert!(example.body.is_empty() && example.headers.is_empty());

    // An environment changes the base path.
    let env = Environment::load(&c, "prod").unwrap();
    let (mock, _) = Mock::build(&c, Some(&env));
    assert!(mock.routes.iter().any(|r| r.path() == "/v2/users/{{id}}"));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn examples_round_trip_and_validate() {
    let text = SHOP.iter().find(|(p, _)| *p == "users/get.toml").unwrap().1;
    let file: RequestFile = toml::from_str(text).unwrap();
    file.validate().unwrap();
    assert_eq!(file.examples.len(), 3);
    let saved = snapreq_collection::save::to_toml(&file).unwrap();
    assert!(saved.contains("[[examples]]"), "{saved}");
    assert!(saved.contains("[examples.match]"), "{saved}");
    let again: RequestFile = toml::from_str(&saved).unwrap();
    assert_eq!(again, file);

    for (bad, why) in [
        ("[[examples]]\nname = \"\"\n", "needs a `name`"),
        (
            "[[examples]]\nname = \"a\"\n[[examples]]\nname = \"a\"\n",
            "two examples",
        ),
        ("[[examples]]\nname = \"a\"\nstatus = 99\n", "status 99"),
        (
            "[[examples]]\nname = \"a\"\nbody = \"x\"\nbody_file = \"y\"\n",
            "both",
        ),
        (
            "[[examples]]\nname = \"a\"\n[examples.headers]\n\"bad header\" = \"x\"\n",
            "invalid header",
        ),
    ] {
        let file: RequestFile = toml::from_str(&format!("url = \"http://a.test\"\n{bad}")).unwrap();
        let err = file.validate().unwrap_err();
        assert!(err.contains(why), "{bad}: {err}");
    }
    let ws: RequestFile =
        toml::from_str("url = \"ws://a.test\"\n[[examples]]\nname = \"a\"\n").unwrap();
    assert!(ws.validate().unwrap_err().contains("only HTTP"));
    assert!(
        toml::from_str::<RequestFile>(
            "url = \"http://a\"\n[[examples]]\nname = \"a\"\nstatuz = 1\n"
        )
        .is_err()
    );
}
