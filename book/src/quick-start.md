# Quick start

This walk-through needs nothing but `snapreq`: it uses the built-in mock server as the API.

## 1. Send a request

```sh
snapreq send https://example.com -v
snapreq send POST https://httpbin.org/post --json '{"name": "snap"}'
```

`-v` shows the connection, TLS and timing trace on stderr; the response body goes to stdout.

## 2. Create a collection

A collection is a directory of TOML files, one per request:

```sh
snapreq new collection my-api
snapreq new request my-api/users/get-user.toml '{{base_url}}/users/{{id}}' --name "Get user"
```

Give the collection its variables in `my-api/snapreq.toml`:

```toml
format = 1
name = "my-api"

[vars]
base_url = "http://127.0.0.1:8080"
id = "1"
```

And add checks, plus an example response for the mock server, to `my-api/users/get-user.toml`:

```toml
name = "Get user"
url = "{{base_url}}/users/{{id}}"

[assert]
status = 200

[assert.json]
"$.name" = "Ada"

[[examples]]
name = "ada"
body = '{"id": 1, "name": "Ada"}'
```

## 3. Serve the examples

In a second terminal:

```sh
snapreq mock my-api
```

## 4. Send and run

```sh
snapreq send -c my-api users/get-user
```

```text
{
  "id": 1,
  "name": "Ada"
}
✓ status equals 200
✓ json $.name equals "Ada"
assertions: 2 passed
```

Run every request of the collection, as a CI job would (add `--junit report.xml` for a report):

```sh
snapreq run my-api
```

```text
✓  1  users/get-user  GET http://127.0.0.1:8080/users/1 → 200  0.5 ms
run passed: 1 of 1 requests
```

## 5. Open the web UI

```sh
snapreq serve --workspace .
```

Open <http://127.0.0.1:7878>: `my-api` is in the sidebar. Send the request and open the **Debug** tab for
the waterfall, TLS details and wire log.

## Next

- [Collections: file format](FORMAT.md): environments, secrets, auth, flows, scripts.
- [Running in CI](CI.md): exit codes, secrets and reports in pipelines.
- [The command line](CLI.md): every command explained.
