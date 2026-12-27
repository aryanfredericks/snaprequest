# SnapRequest

**Fast, open-source, self-hosted HTTP API testing and debugging.**

SnapRequest is one Rust binary, `snapreq`, with:

- **A command line** for sending requests and running test collections in CI: checks, captured
  variables, flows, data-driven runs, JUnit and HTML reports.
- **A self-hosted server with a web UI** (`snapreq serve`) for building and debugging requests in the
  browser, with accounts, workspaces and roles for teams.
- **A desktop app** with the same UI, for a single machine.
- **Detailed traces** of every request: DNS, TCP connect, TLS handshake (version, cipher, certificates),
  time to first byte, download time, redirects and the raw bytes on the wire, shown as a waterfall.
- **Git-friendly collections**: plain TOML files, one per request, with environments, variables and
  secrets that never end up in the files.
- **More than plain HTTP**: WebSockets, Server-Sent Events, GraphQL (with introspection), gRPC (reflection
  or proto files), load tests (`snapreq bench`) and a mock server (`snapreq mock`).
- **Imports and exports**: cURL, Postman (with scripts), OpenAPI, Insomnia, HAR and Hurl in; cURL,
  Python, JavaScript, Go, Rust and HAR out.

No cloud account. No telemetry. MIT licensed.

## Where to start

- New here: [install it](installation.md), then follow the [quick start](quick-start.md).
- Writing collections: [the file format](FORMAT.md).
- Testing in a pipeline: [running in CI](CI.md).
- Running it for a team: [self-hosting the server](SERVER.md).
- Every option of every command: the [command reference](reference/commands.md).
