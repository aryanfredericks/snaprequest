# Command reference

<!-- Generated from the CLI definition by a test in crates/snapreq-cli/src/main.rs: run `SNAPREQ_UPDATE_DOCS=1 cargo test -p snapreq-cli command_reference` after changing options. -->

The output of `--help` for every command. Exit codes and output formats are described in the
[CLI guide](../CLI.md).

## `snapreq`

```text
SnapRequest: fast, self-hosted HTTP API testing and debugging

Usage: snapreq [OPTIONS] <COMMAND>

Commands:
  send        Send one HTTP request and show the response.
  run         Run a flow, a folder or a whole collection, with checks and captures.
  ws          Open a WebSocket, send messages and print what arrives.
  grpc        Call a gRPC method, or list and describe a server's services.
  introspect  Fetch a GraphQL schema by introspection and print it as SDL.
  sse         Read a Server-Sent Events stream and print each event as it arrives.
  bench       Load test: send one request many times from concurrent workers and report latency
              percentiles, throughput, status codes and errors.
  mock        Serve the `[[examples]]` of a collection's request files as a mock API.
  serve       Start the self-hosted server (API and web UI).
  ls          List the folders, requests and flows of a collection
  import      Import requests into a new collection: cURL commands, Postman collections (v2.1, with
              environments), OpenAPI 3.x, Insomnia exports, HAR recordings and Hurl files (as a flow).
  new         Create a collection or a request file
  secret      Manage secret values (stored outside the collection, never committed)
  tokens      Manage cached OAuth 2.0 tokens
  user        Manage the server's accounts (for `snapreq serve` with accounts on).
  audit       Show the server's audit log (logins, tokens, workspaces, members, secrets), newest first
  backup      Back up the server's data: database, config and workspace in one .tar.gz.
  restore     Restore a backup made with `snapreq backup` (stop the server first)
  help        Print this message or the help of the given subcommand(s)

Options:
      --log-level <LOG_LEVEL>
          Internal log level for SnapRequest itself (error, warn, info, debug, trace). Overridden by the `SNAPREQ_LOG` environment variable. Default: `warn`, or `info` for `serve` (one line per API request)

  -h, --help
          Print help

  -V, --version
          Print version
```

## `snapreq send`

```text
Send one HTTP request and show the response.

Examples:
  snapreq send https://httpbin.org/get
  snapreq send POST https://api.example.com/users --json '{"name":"snap"}'
  snapreq send PUT https://api.example.com/avatar -F image=@me.png -H 'Authorization: Bearer TOKEN'
  snapreq send my-api/users/create-user.toml -e dev --var name=snap
  snapreq send -c my-api users/create-user -e prod

Usage: snapreq send [OPTIONS] <TARGET>...

Arguments:
  <TARGET>...
          `[METHOD] URL`, a request file (`dir/req.toml`), or a request key with `-c`. The method defaults to GET, or POST when a body is given

Options:
      --log-level <LOG_LEVEL>
          Internal log level for SnapRequest itself (error, warn, info, debug, trace). Overridden by the `SNAPREQ_LOG` environment variable. Default: `warn`, or `info` for `serve` (one line per API request)

  -h, --help
          Print help (see a summary with '-h')

Collection:
  -c, --collection <DIR>
          Collection directory; TARGET is then a request key such as `users/create-user`

  -e, --env <NAME>
          Environment to use (`environments/<NAME>.toml`)

      --no-assert
          Do not run the request file's `[assert]` checks

      --var <NAME=VALUE>
          Set a variable for this run, `name=value` (highest precedence). Repeatable

Auth:
  -u, --user <USER[:PASSWORD]>
          Basic auth, `USER[:PASSWORD]`. Without a password you are asked for one (on a terminal), which keeps it out of the shell history

      --digest
          Use Digest auth with the `-u` credentials instead of Basic

      --bearer <TOKEN>
          Bearer token auth (`Authorization: Bearer TOKEN`)

      --api-key <NAME=VALUE>
          API key auth, `NAME=VALUE`; sent as a header unless `--api-key-in query`

      --api-key-in <WHERE>
          Where `--api-key` goes
          
          [default: header]
          [possible values: header, query]

      --oauth2 <GRANT>
          OAuth 2.0 with this grant; needs `--token-url` and `--client-id`. The password grant takes the user's credentials from `-u`. Tokens are cached and refreshed (see `snapreq tokens`)
          
          [possible values: client-credentials, password, authorization-code]

      --token-url <URL>
          OAuth 2.0 token endpoint

      --auth-url <URL>
          OAuth 2.0 authorization endpoint (authorization code grant)

      --client-id <ID>
          OAuth 2.0 client id

      --client-secret <SECRET>
          OAuth 2.0 client secret (omit for public clients)

      --scope <SCOPES>
          OAuth 2.0 scopes, space-separated

      --redirect-uri <URI>
          Loopback redirect URI for the authorization code grant (default `http://127.0.0.1:<random port>/callback`)

      --aws-sigv4 <REGION/SERVICE>
          AWS Signature V4 for `REGION/SERVICE` (for example `eu-west-1/s3`). Credentials come from `AWS_ACCESS_KEY_ID`, `AWS_SECRET_ACCESS_KEY` and optionally `AWS_SESSION_TOKEN`

      --no-auth
          Send no auth, even if the collection or folder defines one

Request:
  -H, --header <HEADER>
          Request header, `Name: value`. Repeatable

  -q, --query <NAME=VALUE>
          Query parameter, `name=value`. Repeatable

  -d, --data <BODY>
          Raw body text, or `@path` to send a file

      --json <JSON>
          JSON body text, or `@path` to send a JSON file. Sets `Content-Type: application/json`

      --form <NAME=VALUE>
          URL-encoded form field, `name=value`. Repeatable

  -F, --multipart <FIELD>
          Multipart field, `name=value` or `name=@path[;type=mime]`. Repeatable

      --file <PATH>
          Send this file as the raw body

      --graphql <QUERY>
          A GraphQL query (`@file.graphql` reads a file); sent as JSON, with POST unless a method is given

      --variables <JSON>
          GraphQL variables, a JSON object (`@file.json` reads a file)

      --operation <NAME>
          The GraphQL operation to run, when the query has several

Connection:
  -t, --timeout <SECONDS>
          Total time limit in seconds (0 = none). Default 30

      --connect-timeout <SECONDS>
          Connection time limit in seconds (DNS + TCP + TLS; 0 = none). Default 10

      --http1.1
          Use HTTP/1.1 only

      --http2
          Require HTTP/2 (ALPN for HTTPS, prior knowledge for plain HTTP)

  -x, --proxy <PROXY>
          Proxy URL (`http://`, `socks5://`, `socks5h://`), `direct`, or `env` (default)

      --resolve <HOST:PORT:ADDR>
          Pin a host to addresses: `host:port:addr[,addr]` (port may be `*`). Repeatable

      --no-follow
          Do not follow redirects

      --max-redirs <N>
          Maximum number of redirects to follow. Default 10

      --no-decompress
          Do not ask for or decode compressed responses

      --no-cookies
          Do not send or store cookies

TLS:
  -k, --insecure
          Skip certificate verification (insecure). The trace still says what would have failed

      --cacert <PATH>
          Extra CA certificates to trust (PEM file)

      --cert <PATH>
          Client certificate for mutual TLS (PEM). Use with `--key`

      --key <PATH>
          Private key for `--cert` (PEM)

      --tls-min <VERSION>
          Lowest TLS version allowed
          
          [possible values: 1.2, 1.3]

      --tls-max <VERSION>
          Highest TLS version allowed
          
          [possible values: 1.2, 1.3]

Output:
  -v, --verbose...
          More detail: `-v` request and timings, `-vv` full trace and raw wire bytes

  -p, --print <PARTS>
          What to print: `H` request headers, `B` request body, `h` response status and headers, `b` response body, `m` timings and sizes, `t` timing waterfall. Default `hb` on a terminal, `b` when piped

      --format <FORMAT>
          Output format: `pretty` for people, `json` for one machine-readable document on stdout
          
          [default: pretty]
          [possible values: pretty, json]

  -o, --output <FILE>
          Save the (decoded) response body to FILE instead of printing it. Overwrites FILE

      --export <FORMAT>
          Print the request as code instead of sending it: curl, python, javascript, go or rust. Secret values are read from environment variables (SNAPREQ_SECRET_<NAME>) in the code, never written into it

      --color <WHEN>
          When to use colors

          Possible values:
          - auto:   Colors on a terminal, unless `NO_COLOR` is set
          - always
          - never
          
          [default: auto]

  -f, --fail
          Exit with code 4 when the response status is 400 or higher

      --secret <VALUE>
          Value to hide in all output (for example a token). Repeatable
```

## `snapreq run`

```text
Run a flow, a folder or a whole collection, with checks and captures.

Examples:
  snapreq run my-api/orders/checkout.flow.toml -e staging
  snapreq run -c my-api orders/checkout --var item=sku-1
  snapreq run my-api                     # every request of the collection
  snapreq run -c my-api --folder users --data users.csv

Usage: snapreq run [OPTIONS] [TARGET]

Arguments:
  [TARGET]
          A flow file, a collection or folder directory, or (with `-c`, or from inside a collection) a flow or folder key. Default: the collection around the current directory

Options:
  -c, --collection <DIR>
          Collection directory; TARGET is then a flow or folder key

      --log-level <LOG_LEVEL>
          Internal log level for SnapRequest itself (error, warn, info, debug, trace). Overridden by the `SNAPREQ_LOG` environment variable. Default: `warn`, or `info` for `serve` (one line per API request)

      --folder <FOLDER>
          Run only the requests of this folder (`users`, `users/admin`)

  -n, --iterations <N>
          Run everything this many times (fresh captures each time)

      --data <FILE>
          Data-driven run: one iteration per row of a CSV (header row = variable names) or JSON (array of objects) file

  -e, --env <NAME>
          Environment to use (`environments/<NAME>.toml`)

      --var <NAME=VALUE>
          Set a variable for the whole run, `name=value` (wins over flow and step variables)

      --bail
          Stop at the first failing request (flows always stop at a failing step); later iterations are skipped

      --delay <MS>
          Pause between requests (and flow steps), in milliseconds

      --parallel <N>
          Run up to N iterations (data rows) at the same time. Requests within an iteration always run in order
          
          [default: 1]

  -v, --verbose...
          Show every check and capture; `-vv` also the trace of a failing step with wire bytes

      --format <FORMAT>
          Output format
          
          [default: pretty]
          [possible values: pretty, json]

      --color <WHEN>
          Possible values:
          - auto:   Colors on a terminal, unless `NO_COLOR` is set
          - always
          - never
          
          [default: auto]

  -k, --insecure
          Skip TLS certificate verification for every request

  -t, --timeout <SECONDS>
          Total time limit per request in seconds

      --secret <VALUE>
          Value to hide in all output. Repeatable

      --report <FORMAT:FILE>
          Write a report: `junit:FILE`, `html:FILE`, `json:FILE` (with full traces) or `har:FILE` (every exchange, secrets and credentials redacted). Repeatable

  -h, --help
          Print help (see a summary with '-h')
```

## `snapreq ws`

```text
Open a WebSocket, send messages and print what arrives.

Sent messages are printed as `> …`, received ones as `< …` (`--format json`: one JSON
object per line). Lines typed on stdin are sent when no --send or --message is given
(or with -i). After everything is sent, the connection is closed once nothing has
arrived for --wait seconds.

Examples:
  snapreq ws wss://echo.example.com/ws --send hello
  snapreq ws ws://localhost:8080/chat -H 'Authorization: Bearer TOKEN' -i
  snapreq ws -c my-api chat/room --message join --count 5 -e dev

Usage: snapreq ws [OPTIONS] <TARGET>...

Arguments:
  <TARGET>...
          `[METHOD] URL`, a request file (`dir/req.toml`), or a request key with `-c`. The method defaults to GET, or POST when a body is given

Options:
      --log-level <LOG_LEVEL>
          Internal log level for SnapRequest itself (error, warn, info, debug, trace). Overridden by the `SNAPREQ_LOG` environment variable. Default: `warn`, or `info` for `serve` (one line per API request)

  -h, --help
          Print help (see a summary with '-h')

WebSocket:
  -m, --send <TEXT>
          Send this text message once connected. Repeatable

      --message <NAME>
          Send a saved message of the request file (`[[websocket.messages]]`) by name, before the --send ones; `all` sends every saved message. Repeatable

      --subprotocol <NAME>
          Offer this subprotocol (replaces the request file's). Repeatable

  -i, --interactive
          Also send each line read from stdin

  -n, --count <N>
          Close after receiving this many text or binary messages

      --wait <SECONDS>
          Once everything is sent, close after this many seconds without a message (`0`: wait until the server closes)
          
          [default: 2]

Collection:
  -c, --collection <DIR>
          Collection directory; TARGET is then a request key such as `users/create-user`

  -e, --env <NAME>
          Environment to use (`environments/<NAME>.toml`)

      --no-assert
          Do not run the request file's `[assert]` checks

      --var <NAME=VALUE>
          Set a variable for this run, `name=value` (highest precedence). Repeatable

Auth:
  -u, --user <USER[:PASSWORD]>
          Basic auth, `USER[:PASSWORD]`. Without a password you are asked for one (on a terminal), which keeps it out of the shell history

      --digest
          Use Digest auth with the `-u` credentials instead of Basic

      --bearer <TOKEN>
          Bearer token auth (`Authorization: Bearer TOKEN`)

      --api-key <NAME=VALUE>
          API key auth, `NAME=VALUE`; sent as a header unless `--api-key-in query`

      --api-key-in <WHERE>
          Where `--api-key` goes
          
          [default: header]
          [possible values: header, query]

      --oauth2 <GRANT>
          OAuth 2.0 with this grant; needs `--token-url` and `--client-id`. The password grant takes the user's credentials from `-u`. Tokens are cached and refreshed (see `snapreq tokens`)
          
          [possible values: client-credentials, password, authorization-code]

      --token-url <URL>
          OAuth 2.0 token endpoint

      --auth-url <URL>
          OAuth 2.0 authorization endpoint (authorization code grant)

      --client-id <ID>
          OAuth 2.0 client id

      --client-secret <SECRET>
          OAuth 2.0 client secret (omit for public clients)

      --scope <SCOPES>
          OAuth 2.0 scopes, space-separated

      --redirect-uri <URI>
          Loopback redirect URI for the authorization code grant (default `http://127.0.0.1:<random port>/callback`)

      --aws-sigv4 <REGION/SERVICE>
          AWS Signature V4 for `REGION/SERVICE` (for example `eu-west-1/s3`). Credentials come from `AWS_ACCESS_KEY_ID`, `AWS_SECRET_ACCESS_KEY` and optionally `AWS_SESSION_TOKEN`

      --no-auth
          Send no auth, even if the collection or folder defines one

Request:
  -H, --header <HEADER>
          Request header, `Name: value`. Repeatable

  -q, --query <NAME=VALUE>
          Query parameter, `name=value`. Repeatable

  -d, --data <BODY>
          Raw body text, or `@path` to send a file

      --json <JSON>
          JSON body text, or `@path` to send a JSON file. Sets `Content-Type: application/json`

      --form <NAME=VALUE>
          URL-encoded form field, `name=value`. Repeatable

  -F, --multipart <FIELD>
          Multipart field, `name=value` or `name=@path[;type=mime]`. Repeatable

      --file <PATH>
          Send this file as the raw body

      --graphql <QUERY>
          A GraphQL query (`@file.graphql` reads a file); sent as JSON, with POST unless a method is given

      --variables <JSON>
          GraphQL variables, a JSON object (`@file.json` reads a file)

      --operation <NAME>
          The GraphQL operation to run, when the query has several

Connection:
  -t, --timeout <SECONDS>
          Total time limit in seconds (0 = none). Default 30

      --connect-timeout <SECONDS>
          Connection time limit in seconds (DNS + TCP + TLS; 0 = none). Default 10

      --http1.1
          Use HTTP/1.1 only

      --http2
          Require HTTP/2 (ALPN for HTTPS, prior knowledge for plain HTTP)

  -x, --proxy <PROXY>
          Proxy URL (`http://`, `socks5://`, `socks5h://`), `direct`, or `env` (default)

      --resolve <HOST:PORT:ADDR>
          Pin a host to addresses: `host:port:addr[,addr]` (port may be `*`). Repeatable

      --no-follow
          Do not follow redirects

      --max-redirs <N>
          Maximum number of redirects to follow. Default 10

      --no-decompress
          Do not ask for or decode compressed responses

      --no-cookies
          Do not send or store cookies

TLS:
  -k, --insecure
          Skip certificate verification (insecure). The trace still says what would have failed

      --cacert <PATH>
          Extra CA certificates to trust (PEM file)

      --cert <PATH>
          Client certificate for mutual TLS (PEM). Use with `--key`

      --key <PATH>
          Private key for `--cert` (PEM)

      --tls-min <VERSION>
          Lowest TLS version allowed
          
          [possible values: 1.2, 1.3]

      --tls-max <VERSION>
          Highest TLS version allowed
          
          [possible values: 1.2, 1.3]

Output:
  -v, --verbose...
          More detail: `-v` request and timings, `-vv` full trace and raw wire bytes

  -p, --print <PARTS>
          What to print: `H` request headers, `B` request body, `h` response status and headers, `b` response body, `m` timings and sizes, `t` timing waterfall. Default `hb` on a terminal, `b` when piped

      --format <FORMAT>
          Output format: `pretty` for people, `json` for one machine-readable document on stdout
          
          [default: pretty]
          [possible values: pretty, json]

  -o, --output <FILE>
          Save the (decoded) response body to FILE instead of printing it. Overwrites FILE

      --export <FORMAT>
          Print the request as code instead of sending it: curl, python, javascript, go or rust. Secret values are read from environment variables (SNAPREQ_SECRET_<NAME>) in the code, never written into it

      --color <WHEN>
          When to use colors

          Possible values:
          - auto:   Colors on a terminal, unless `NO_COLOR` is set
          - always
          - never
          
          [default: auto]

  -f, --fail
          Exit with code 4 when the response status is 400 or higher

      --secret <VALUE>
          Value to hide in all output (for example a token). Repeatable
```

## `snapreq grpc`

```text
Call a gRPC method, or list and describe a server's services.

Services come from server reflection, or from proto files (--proto). Messages are JSON
(proto3 mapping); responses are printed as they arrive, the status on stderr. Metadata
comes from -H and the auth options.

Examples:
  snapreq grpc localhost:50051 --list
  snapreq grpc localhost:50051 shop.v1.Orders/Get -m '{"id": 7}'
  snapreq grpc grpcs://api.example.com shop.v1.Orders/Upload -m '{}' -m '{}' --proto shop.proto
  snapreq grpc -c my-api orders/get -e dev --describe shop.v1.Orders/Get

Usage: snapreq grpc [OPTIONS] <TARGET>...

Arguments:
  <TARGET>...
          `[METHOD] URL`, a request file (`dir/req.toml`), or a request key with `-c`. The method defaults to GET, or POST when a body is given

Options:
      --log-level <LOG_LEVEL>
          Internal log level for SnapRequest itself (error, warn, info, debug, trace). Overridden by the `SNAPREQ_LOG` environment variable. Default: `warn`, or `info` for `serve` (one line per API request)

  -h, --help
          Print help (see a summary with '-h')

gRPC:
  -m, --message <JSON>
          A request message as JSON (`@file.json` reads a file); repeat for client streaming

      --rpc <METHOD>
          The method (`package.Service/Method`), for collection requests (replaces the file's)

      --list
          List the services and their methods

      --describe <NAME>
          Describe a service, method or message (methods: with a JSON template of the input)

      --proto <FILE>
          A proto file describing the services (instead of server reflection). Repeatable

  -I, --import-path <DIR>
          An import path for the proto files. Repeatable

Collection:
  -c, --collection <DIR>
          Collection directory; TARGET is then a request key such as `users/create-user`

  -e, --env <NAME>
          Environment to use (`environments/<NAME>.toml`)

      --no-assert
          Do not run the request file's `[assert]` checks

      --var <NAME=VALUE>
          Set a variable for this run, `name=value` (highest precedence). Repeatable

Auth:
  -u, --user <USER[:PASSWORD]>
          Basic auth, `USER[:PASSWORD]`. Without a password you are asked for one (on a terminal), which keeps it out of the shell history

      --digest
          Use Digest auth with the `-u` credentials instead of Basic

      --bearer <TOKEN>
          Bearer token auth (`Authorization: Bearer TOKEN`)

      --api-key <NAME=VALUE>
          API key auth, `NAME=VALUE`; sent as a header unless `--api-key-in query`

      --api-key-in <WHERE>
          Where `--api-key` goes
          
          [default: header]
          [possible values: header, query]

      --oauth2 <GRANT>
          OAuth 2.0 with this grant; needs `--token-url` and `--client-id`. The password grant takes the user's credentials from `-u`. Tokens are cached and refreshed (see `snapreq tokens`)
          
          [possible values: client-credentials, password, authorization-code]

      --token-url <URL>
          OAuth 2.0 token endpoint

      --auth-url <URL>
          OAuth 2.0 authorization endpoint (authorization code grant)

      --client-id <ID>
          OAuth 2.0 client id

      --client-secret <SECRET>
          OAuth 2.0 client secret (omit for public clients)

      --scope <SCOPES>
          OAuth 2.0 scopes, space-separated

      --redirect-uri <URI>
          Loopback redirect URI for the authorization code grant (default `http://127.0.0.1:<random port>/callback`)

      --aws-sigv4 <REGION/SERVICE>
          AWS Signature V4 for `REGION/SERVICE` (for example `eu-west-1/s3`). Credentials come from `AWS_ACCESS_KEY_ID`, `AWS_SECRET_ACCESS_KEY` and optionally `AWS_SESSION_TOKEN`

      --no-auth
          Send no auth, even if the collection or folder defines one

Request:
  -H, --header <HEADER>
          Request header, `Name: value`. Repeatable

  -q, --query <NAME=VALUE>
          Query parameter, `name=value`. Repeatable

  -d, --data <BODY>
          Raw body text, or `@path` to send a file

      --json <JSON>
          JSON body text, or `@path` to send a JSON file. Sets `Content-Type: application/json`

      --form <NAME=VALUE>
          URL-encoded form field, `name=value`. Repeatable

  -F, --multipart <FIELD>
          Multipart field, `name=value` or `name=@path[;type=mime]`. Repeatable

      --file <PATH>
          Send this file as the raw body

      --graphql <QUERY>
          A GraphQL query (`@file.graphql` reads a file); sent as JSON, with POST unless a method is given

      --variables <JSON>
          GraphQL variables, a JSON object (`@file.json` reads a file)

      --operation <NAME>
          The GraphQL operation to run, when the query has several

Connection:
  -t, --timeout <SECONDS>
          Total time limit in seconds (0 = none). Default 30

      --connect-timeout <SECONDS>
          Connection time limit in seconds (DNS + TCP + TLS; 0 = none). Default 10

      --http1.1
          Use HTTP/1.1 only

      --http2
          Require HTTP/2 (ALPN for HTTPS, prior knowledge for plain HTTP)

  -x, --proxy <PROXY>
          Proxy URL (`http://`, `socks5://`, `socks5h://`), `direct`, or `env` (default)

      --resolve <HOST:PORT:ADDR>
          Pin a host to addresses: `host:port:addr[,addr]` (port may be `*`). Repeatable

      --no-follow
          Do not follow redirects

      --max-redirs <N>
          Maximum number of redirects to follow. Default 10

      --no-decompress
          Do not ask for or decode compressed responses

      --no-cookies
          Do not send or store cookies

TLS:
  -k, --insecure
          Skip certificate verification (insecure). The trace still says what would have failed

      --cacert <PATH>
          Extra CA certificates to trust (PEM file)

      --cert <PATH>
          Client certificate for mutual TLS (PEM). Use with `--key`

      --key <PATH>
          Private key for `--cert` (PEM)

      --tls-min <VERSION>
          Lowest TLS version allowed
          
          [possible values: 1.2, 1.3]

      --tls-max <VERSION>
          Highest TLS version allowed
          
          [possible values: 1.2, 1.3]

Output:
  -v, --verbose...
          More detail: `-v` request and timings, `-vv` full trace and raw wire bytes

  -p, --print <PARTS>
          What to print: `H` request headers, `B` request body, `h` response status and headers, `b` response body, `m` timings and sizes, `t` timing waterfall. Default `hb` on a terminal, `b` when piped

      --format <FORMAT>
          Output format: `pretty` for people, `json` for one machine-readable document on stdout
          
          [default: pretty]
          [possible values: pretty, json]

  -o, --output <FILE>
          Save the (decoded) response body to FILE instead of printing it. Overwrites FILE

      --export <FORMAT>
          Print the request as code instead of sending it: curl, python, javascript, go or rust. Secret values are read from environment variables (SNAPREQ_SECRET_<NAME>) in the code, never written into it

      --color <WHEN>
          When to use colors

          Possible values:
          - auto:   Colors on a terminal, unless `NO_COLOR` is set
          - always
          - never
          
          [default: auto]

  -f, --fail
          Exit with code 4 when the response status is 400 or higher

      --secret <VALUE>
          Value to hide in all output (for example a token). Repeatable
```

## `snapreq introspect`

```text
Fetch a GraphQL schema by introspection and print it as SDL.

Sends the standard introspection query (POST) with the request's headers, auth and
settings; `--format json` prints the `__schema` object instead.

Examples:
  snapreq introspect https://api.example.com/graphql -H 'Authorization: Bearer TOKEN'
  snapreq introspect -c my-api graphql/me -e dev > schema.graphql

Usage: snapreq introspect [OPTIONS] <TARGET>...

Arguments:
  <TARGET>...
          `[METHOD] URL`, a request file (`dir/req.toml`), or a request key with `-c`. The method defaults to GET, or POST when a body is given

Options:
      --log-level <LOG_LEVEL>
          Internal log level for SnapRequest itself (error, warn, info, debug, trace). Overridden by the `SNAPREQ_LOG` environment variable. Default: `warn`, or `info` for `serve` (one line per API request)

  -h, --help
          Print help (see a summary with '-h')

Collection:
  -c, --collection <DIR>
          Collection directory; TARGET is then a request key such as `users/create-user`

  -e, --env <NAME>
          Environment to use (`environments/<NAME>.toml`)

      --no-assert
          Do not run the request file's `[assert]` checks

      --var <NAME=VALUE>
          Set a variable for this run, `name=value` (highest precedence). Repeatable

Auth:
  -u, --user <USER[:PASSWORD]>
          Basic auth, `USER[:PASSWORD]`. Without a password you are asked for one (on a terminal), which keeps it out of the shell history

      --digest
          Use Digest auth with the `-u` credentials instead of Basic

      --bearer <TOKEN>
          Bearer token auth (`Authorization: Bearer TOKEN`)

      --api-key <NAME=VALUE>
          API key auth, `NAME=VALUE`; sent as a header unless `--api-key-in query`

      --api-key-in <WHERE>
          Where `--api-key` goes
          
          [default: header]
          [possible values: header, query]

      --oauth2 <GRANT>
          OAuth 2.0 with this grant; needs `--token-url` and `--client-id`. The password grant takes the user's credentials from `-u`. Tokens are cached and refreshed (see `snapreq tokens`)
          
          [possible values: client-credentials, password, authorization-code]

      --token-url <URL>
          OAuth 2.0 token endpoint

      --auth-url <URL>
          OAuth 2.0 authorization endpoint (authorization code grant)

      --client-id <ID>
          OAuth 2.0 client id

      --client-secret <SECRET>
          OAuth 2.0 client secret (omit for public clients)

      --scope <SCOPES>
          OAuth 2.0 scopes, space-separated

      --redirect-uri <URI>
          Loopback redirect URI for the authorization code grant (default `http://127.0.0.1:<random port>/callback`)

      --aws-sigv4 <REGION/SERVICE>
          AWS Signature V4 for `REGION/SERVICE` (for example `eu-west-1/s3`). Credentials come from `AWS_ACCESS_KEY_ID`, `AWS_SECRET_ACCESS_KEY` and optionally `AWS_SESSION_TOKEN`

      --no-auth
          Send no auth, even if the collection or folder defines one

Request:
  -H, --header <HEADER>
          Request header, `Name: value`. Repeatable

  -q, --query <NAME=VALUE>
          Query parameter, `name=value`. Repeatable

  -d, --data <BODY>
          Raw body text, or `@path` to send a file

      --json <JSON>
          JSON body text, or `@path` to send a JSON file. Sets `Content-Type: application/json`

      --form <NAME=VALUE>
          URL-encoded form field, `name=value`. Repeatable

  -F, --multipart <FIELD>
          Multipart field, `name=value` or `name=@path[;type=mime]`. Repeatable

      --file <PATH>
          Send this file as the raw body

      --graphql <QUERY>
          A GraphQL query (`@file.graphql` reads a file); sent as JSON, with POST unless a method is given

      --variables <JSON>
          GraphQL variables, a JSON object (`@file.json` reads a file)

      --operation <NAME>
          The GraphQL operation to run, when the query has several

Connection:
  -t, --timeout <SECONDS>
          Total time limit in seconds (0 = none). Default 30

      --connect-timeout <SECONDS>
          Connection time limit in seconds (DNS + TCP + TLS; 0 = none). Default 10

      --http1.1
          Use HTTP/1.1 only

      --http2
          Require HTTP/2 (ALPN for HTTPS, prior knowledge for plain HTTP)

  -x, --proxy <PROXY>
          Proxy URL (`http://`, `socks5://`, `socks5h://`), `direct`, or `env` (default)

      --resolve <HOST:PORT:ADDR>
          Pin a host to addresses: `host:port:addr[,addr]` (port may be `*`). Repeatable

      --no-follow
          Do not follow redirects

      --max-redirs <N>
          Maximum number of redirects to follow. Default 10

      --no-decompress
          Do not ask for or decode compressed responses

      --no-cookies
          Do not send or store cookies

TLS:
  -k, --insecure
          Skip certificate verification (insecure). The trace still says what would have failed

      --cacert <PATH>
          Extra CA certificates to trust (PEM file)

      --cert <PATH>
          Client certificate for mutual TLS (PEM). Use with `--key`

      --key <PATH>
          Private key for `--cert` (PEM)

      --tls-min <VERSION>
          Lowest TLS version allowed
          
          [possible values: 1.2, 1.3]

      --tls-max <VERSION>
          Highest TLS version allowed
          
          [possible values: 1.2, 1.3]

Output:
  -v, --verbose...
          More detail: `-v` request and timings, `-vv` full trace and raw wire bytes

  -p, --print <PARTS>
          What to print: `H` request headers, `B` request body, `h` response status and headers, `b` response body, `m` timings and sizes, `t` timing waterfall. Default `hb` on a terminal, `b` when piped

      --format <FORMAT>
          Output format: `pretty` for people, `json` for one machine-readable document on stdout
          
          [default: pretty]
          [possible values: pretty, json]

  -o, --output <FILE>
          Save the (decoded) response body to FILE instead of printing it. Overwrites FILE

      --export <FORMAT>
          Print the request as code instead of sending it: curl, python, javascript, go or rust. Secret values are read from environment variables (SNAPREQ_SECRET_<NAME>) in the code, never written into it

      --color <WHEN>
          When to use colors

          Possible values:
          - auto:   Colors on a terminal, unless `NO_COLOR` is set
          - always
          - never
          
          [default: auto]

  -f, --fail
          Exit with code 4 when the response status is 400 or higher

      --secret <VALUE>
          Value to hide in all output (for example a token). Repeatable
```

## `snapreq sse`

```text
Read a Server-Sent Events stream and print each event as it arrives.

Events are printed in the stream's own format (`id:`, `event:`, `data:` lines;
`--format json`: one JSON object per line). The stream is read until the server ends
it, --max-events or --duration is reached, or Ctrl-C.

Examples:
  snapreq sse https://api.example.com/events --max-events 10
  snapreq sse -c my-api prices/stream -e dev --duration 30 --event price
  snapreq sse http://localhost:8080/feed --last-event-id 42 --format json

Usage: snapreq sse [OPTIONS] <TARGET>...

Arguments:
  <TARGET>...
          `[METHOD] URL`, a request file (`dir/req.toml`), or a request key with `-c`. The method defaults to GET, or POST when a body is given

Options:
      --log-level <LOG_LEVEL>
          Internal log level for SnapRequest itself (error, warn, info, debug, trace). Overridden by the `SNAPREQ_LOG` environment variable. Default: `warn`, or `info` for `serve` (one line per API request)

  -h, --help
          Print help (see a summary with '-h')

Events:
  -n, --max-events <N>
          Stop after this many events

      --duration <SECONDS>
          Stop after this many seconds

      --last-event-id <ID>
          Resume a stream: send `Last-Event-ID`

      --event <TYPE>
          Only print (and count) events of this type. Repeatable

Collection:
  -c, --collection <DIR>
          Collection directory; TARGET is then a request key such as `users/create-user`

  -e, --env <NAME>
          Environment to use (`environments/<NAME>.toml`)

      --no-assert
          Do not run the request file's `[assert]` checks

      --var <NAME=VALUE>
          Set a variable for this run, `name=value` (highest precedence). Repeatable

Auth:
  -u, --user <USER[:PASSWORD]>
          Basic auth, `USER[:PASSWORD]`. Without a password you are asked for one (on a terminal), which keeps it out of the shell history

      --digest
          Use Digest auth with the `-u` credentials instead of Basic

      --bearer <TOKEN>
          Bearer token auth (`Authorization: Bearer TOKEN`)

      --api-key <NAME=VALUE>
          API key auth, `NAME=VALUE`; sent as a header unless `--api-key-in query`

      --api-key-in <WHERE>
          Where `--api-key` goes
          
          [default: header]
          [possible values: header, query]

      --oauth2 <GRANT>
          OAuth 2.0 with this grant; needs `--token-url` and `--client-id`. The password grant takes the user's credentials from `-u`. Tokens are cached and refreshed (see `snapreq tokens`)
          
          [possible values: client-credentials, password, authorization-code]

      --token-url <URL>
          OAuth 2.0 token endpoint

      --auth-url <URL>
          OAuth 2.0 authorization endpoint (authorization code grant)

      --client-id <ID>
          OAuth 2.0 client id

      --client-secret <SECRET>
          OAuth 2.0 client secret (omit for public clients)

      --scope <SCOPES>
          OAuth 2.0 scopes, space-separated

      --redirect-uri <URI>
          Loopback redirect URI for the authorization code grant (default `http://127.0.0.1:<random port>/callback`)

      --aws-sigv4 <REGION/SERVICE>
          AWS Signature V4 for `REGION/SERVICE` (for example `eu-west-1/s3`). Credentials come from `AWS_ACCESS_KEY_ID`, `AWS_SECRET_ACCESS_KEY` and optionally `AWS_SESSION_TOKEN`

      --no-auth
          Send no auth, even if the collection or folder defines one

Request:
  -H, --header <HEADER>
          Request header, `Name: value`. Repeatable

  -q, --query <NAME=VALUE>
          Query parameter, `name=value`. Repeatable

  -d, --data <BODY>
          Raw body text, or `@path` to send a file

      --json <JSON>
          JSON body text, or `@path` to send a JSON file. Sets `Content-Type: application/json`

      --form <NAME=VALUE>
          URL-encoded form field, `name=value`. Repeatable

  -F, --multipart <FIELD>
          Multipart field, `name=value` or `name=@path[;type=mime]`. Repeatable

      --file <PATH>
          Send this file as the raw body

      --graphql <QUERY>
          A GraphQL query (`@file.graphql` reads a file); sent as JSON, with POST unless a method is given

      --variables <JSON>
          GraphQL variables, a JSON object (`@file.json` reads a file)

      --operation <NAME>
          The GraphQL operation to run, when the query has several

Connection:
  -t, --timeout <SECONDS>
          Total time limit in seconds (0 = none). Default 30

      --connect-timeout <SECONDS>
          Connection time limit in seconds (DNS + TCP + TLS; 0 = none). Default 10

      --http1.1
          Use HTTP/1.1 only

      --http2
          Require HTTP/2 (ALPN for HTTPS, prior knowledge for plain HTTP)

  -x, --proxy <PROXY>
          Proxy URL (`http://`, `socks5://`, `socks5h://`), `direct`, or `env` (default)

      --resolve <HOST:PORT:ADDR>
          Pin a host to addresses: `host:port:addr[,addr]` (port may be `*`). Repeatable

      --no-follow
          Do not follow redirects

      --max-redirs <N>
          Maximum number of redirects to follow. Default 10

      --no-decompress
          Do not ask for or decode compressed responses

      --no-cookies
          Do not send or store cookies

TLS:
  -k, --insecure
          Skip certificate verification (insecure). The trace still says what would have failed

      --cacert <PATH>
          Extra CA certificates to trust (PEM file)

      --cert <PATH>
          Client certificate for mutual TLS (PEM). Use with `--key`

      --key <PATH>
          Private key for `--cert` (PEM)

      --tls-min <VERSION>
          Lowest TLS version allowed
          
          [possible values: 1.2, 1.3]

      --tls-max <VERSION>
          Highest TLS version allowed
          
          [possible values: 1.2, 1.3]

Output:
  -v, --verbose...
          More detail: `-v` request and timings, `-vv` full trace and raw wire bytes

  -p, --print <PARTS>
          What to print: `H` request headers, `B` request body, `h` response status and headers, `b` response body, `m` timings and sizes, `t` timing waterfall. Default `hb` on a terminal, `b` when piped

      --format <FORMAT>
          Output format: `pretty` for people, `json` for one machine-readable document on stdout
          
          [default: pretty]
          [possible values: pretty, json]

  -o, --output <FILE>
          Save the (decoded) response body to FILE instead of printing it. Overwrites FILE

      --export <FORMAT>
          Print the request as code instead of sending it: curl, python, javascript, go or rust. Secret values are read from environment variables (SNAPREQ_SECRET_<NAME>) in the code, never written into it

      --color <WHEN>
          When to use colors

          Possible values:
          - auto:   Colors on a terminal, unless `NO_COLOR` is set
          - always
          - never
          
          [default: auto]

  -f, --fail
          Exit with code 4 when the response status is 400 or higher

      --secret <VALUE>
          Value to hide in all output (for example a token). Repeatable
```

## `snapreq bench`

```text
Load test: send one request many times from concurrent workers and report latency
percentiles, throughput, status codes and errors.

Without -n or --duration, 200 requests are sent. Variables are resolved once; every
request is the same. `[assert]` checks of a collection request run on every response.

Examples:
  snapreq bench http://localhost:8080/health -n 1000 -C 50
  snapreq bench -c my-api users/list -e staging --duration 30 --rate 200
  snapreq bench POST http://localhost:8080/orders --json '{"sku":1}' -n 500 --format json

Usage: snapreq bench [OPTIONS] <TARGET>...

Arguments:
  <TARGET>...
          `[METHOD] URL`, a request file (`dir/req.toml`), or a request key with `-c`. The method defaults to GET, or POST when a body is given

Options:
      --log-level <LOG_LEVEL>
          Internal log level for SnapRequest itself (error, warn, info, debug, trace). Overridden by the `SNAPREQ_LOG` environment variable. Default: `warn`, or `info` for `serve` (one line per API request)

  -h, --help
          Print help (see a summary with '-h')

Load:
  -C, --concurrency <N>
          Requests sent at the same time (workers)
          
          [default: 10]

  -n, --requests <N>
          Stop after this many requests (default 200 unless --duration is given)

      --duration <SECONDS>
          Stop after this many seconds; requests still in flight are abandoned

      --rate <PER_SECOND>
          Send at most this many requests per second, across all workers

      --latency-correction
          With --rate, measure latency from when each request was due, not from when it was sent, so a server falling behind shows in the percentiles

Collection:
  -c, --collection <DIR>
          Collection directory; TARGET is then a request key such as `users/create-user`

  -e, --env <NAME>
          Environment to use (`environments/<NAME>.toml`)

      --no-assert
          Do not run the request file's `[assert]` checks

      --var <NAME=VALUE>
          Set a variable for this run, `name=value` (highest precedence). Repeatable

Auth:
  -u, --user <USER[:PASSWORD]>
          Basic auth, `USER[:PASSWORD]`. Without a password you are asked for one (on a terminal), which keeps it out of the shell history

      --digest
          Use Digest auth with the `-u` credentials instead of Basic

      --bearer <TOKEN>
          Bearer token auth (`Authorization: Bearer TOKEN`)

      --api-key <NAME=VALUE>
          API key auth, `NAME=VALUE`; sent as a header unless `--api-key-in query`

      --api-key-in <WHERE>
          Where `--api-key` goes
          
          [default: header]
          [possible values: header, query]

      --oauth2 <GRANT>
          OAuth 2.0 with this grant; needs `--token-url` and `--client-id`. The password grant takes the user's credentials from `-u`. Tokens are cached and refreshed (see `snapreq tokens`)
          
          [possible values: client-credentials, password, authorization-code]

      --token-url <URL>
          OAuth 2.0 token endpoint

      --auth-url <URL>
          OAuth 2.0 authorization endpoint (authorization code grant)

      --client-id <ID>
          OAuth 2.0 client id

      --client-secret <SECRET>
          OAuth 2.0 client secret (omit for public clients)

      --scope <SCOPES>
          OAuth 2.0 scopes, space-separated

      --redirect-uri <URI>
          Loopback redirect URI for the authorization code grant (default `http://127.0.0.1:<random port>/callback`)

      --aws-sigv4 <REGION/SERVICE>
          AWS Signature V4 for `REGION/SERVICE` (for example `eu-west-1/s3`). Credentials come from `AWS_ACCESS_KEY_ID`, `AWS_SECRET_ACCESS_KEY` and optionally `AWS_SESSION_TOKEN`

      --no-auth
          Send no auth, even if the collection or folder defines one

Request:
  -H, --header <HEADER>
          Request header, `Name: value`. Repeatable

  -q, --query <NAME=VALUE>
          Query parameter, `name=value`. Repeatable

  -d, --data <BODY>
          Raw body text, or `@path` to send a file

      --json <JSON>
          JSON body text, or `@path` to send a JSON file. Sets `Content-Type: application/json`

      --form <NAME=VALUE>
          URL-encoded form field, `name=value`. Repeatable

  -F, --multipart <FIELD>
          Multipart field, `name=value` or `name=@path[;type=mime]`. Repeatable

      --file <PATH>
          Send this file as the raw body

      --graphql <QUERY>
          A GraphQL query (`@file.graphql` reads a file); sent as JSON, with POST unless a method is given

      --variables <JSON>
          GraphQL variables, a JSON object (`@file.json` reads a file)

      --operation <NAME>
          The GraphQL operation to run, when the query has several

Connection:
  -t, --timeout <SECONDS>
          Total time limit in seconds (0 = none). Default 30

      --connect-timeout <SECONDS>
          Connection time limit in seconds (DNS + TCP + TLS; 0 = none). Default 10

      --http1.1
          Use HTTP/1.1 only

      --http2
          Require HTTP/2 (ALPN for HTTPS, prior knowledge for plain HTTP)

  -x, --proxy <PROXY>
          Proxy URL (`http://`, `socks5://`, `socks5h://`), `direct`, or `env` (default)

      --resolve <HOST:PORT:ADDR>
          Pin a host to addresses: `host:port:addr[,addr]` (port may be `*`). Repeatable

      --no-follow
          Do not follow redirects

      --max-redirs <N>
          Maximum number of redirects to follow. Default 10

      --no-decompress
          Do not ask for or decode compressed responses

      --no-cookies
          Do not send or store cookies

TLS:
  -k, --insecure
          Skip certificate verification (insecure). The trace still says what would have failed

      --cacert <PATH>
          Extra CA certificates to trust (PEM file)

      --cert <PATH>
          Client certificate for mutual TLS (PEM). Use with `--key`

      --key <PATH>
          Private key for `--cert` (PEM)

      --tls-min <VERSION>
          Lowest TLS version allowed
          
          [possible values: 1.2, 1.3]

      --tls-max <VERSION>
          Highest TLS version allowed
          
          [possible values: 1.2, 1.3]

Output:
  -v, --verbose...
          More detail: `-v` request and timings, `-vv` full trace and raw wire bytes

  -p, --print <PARTS>
          What to print: `H` request headers, `B` request body, `h` response status and headers, `b` response body, `m` timings and sizes, `t` timing waterfall. Default `hb` on a terminal, `b` when piped

      --format <FORMAT>
          Output format: `pretty` for people, `json` for one machine-readable document on stdout
          
          [default: pretty]
          [possible values: pretty, json]

  -o, --output <FILE>
          Save the (decoded) response body to FILE instead of printing it. Overwrites FILE

      --export <FORMAT>
          Print the request as code instead of sending it: curl, python, javascript, go or rust. Secret values are read from environment variables (SNAPREQ_SECRET_<NAME>) in the code, never written into it

      --color <WHEN>
          When to use colors

          Possible values:
          - auto:   Colors on a terminal, unless `NO_COLOR` is set
          - always
          - never
          
          [default: auto]

  -f, --fail
          Exit with code 4 when the response status is 400 or higher

      --secret <VALUE>
          Value to hide in all output (for example a token). Repeatable
```

## `snapreq mock`

```text
Serve the `[[examples]]` of a collection's request files as a mock API.

Each request file with examples becomes a route: its method and URL path (a leading
`{{base}}` is resolved, `{{name}}` path parts match anything). Clients pick an example
with `Prefer: example=NAME` or `Prefer: code=404`; otherwise `[examples.match]`
conditions decide, then the first example without conditions.

Examples:
  snapreq mock my-api                          # http://127.0.0.1:8080
  snapreq mock my-api -e staging --bind 127.0.0.1:9000 --cors
  curl -H 'Prefer: example=not-found' http://127.0.0.1:8080/api/users/7

Usage: snapreq mock [OPTIONS] [COLLECTION]

Arguments:
  [COLLECTION]
          The collection directory (default: the collection containing the current directory)

Options:
  -e, --env <ENV>
          Environment whose variables resolve the base URL (and so the path prefix)

      --log-level <LOG_LEVEL>
          Internal log level for SnapRequest itself (error, warn, info, debug, trace). Overridden by the `SNAPREQ_LOG` environment variable. Default: `warn`, or `info` for `serve` (one line per API request)

      --bind <IP:PORT>
          Address to listen on
          
          [default: 127.0.0.1:8080]

      --cors
          Allow browsers on any origin: answer CORS preflights and add `Access-Control-Allow-Origin: *` to every response

  -q, --quiet
          Do not print a line for every request

  -h, --help
          Print help (see a summary with '-h')
```

## `snapreq serve`

```text
Start the self-hosted server (API and web UI).

Examples:
  snapreq serve                          # http://127.0.0.1:7878
  snapreq serve --bind 127.0.0.1:9000 --data-dir ./snapreq-data
  snapreq serve --bind 0.0.0.0:7878          # accounts on: see `snapreq user add`

Usage: snapreq serve [OPTIONS]

Options:
      --bind <IP:PORT>
          Address to listen on, `IP:PORT` (env `SNAPREQ_BIND`; default 127.0.0.1:7878)

      --log-level <LOG_LEVEL>
          Internal log level for SnapRequest itself (error, warn, info, debug, trace). Overridden by the `SNAPREQ_LOG` environment variable. Default: `warn`, or `info` for `serve` (one line per API request)

      --data-dir <DIR>
          Where the server keeps its state (env `SNAPREQ_DATA_DIR`; default: the platform data directory, e.g. ~/.local/share/snapreq)

      --workspace <DIR>
          Directory with the collections the API serves (env `SNAPREQ_WORKSPACE`; default: `workspace/` in the data directory)

      --config <FILE>
          Config file (env `SNAPREQ_CONFIG`; default: `config.toml` in the data directory)

      --auth <MODE>
          Who may use the server: `none` (no login) or `accounts` (env `SNAPREQ_AUTH`; default: `none` on a loopback address, `accounts` otherwise). Create accounts with `snapreq user add`
          
          [possible values: none, accounts]

      --allow-remote
          Allow a non-loopback address without accounts. Anyone who can reach the server can then send requests from this machine: only do this on a trusted network (env `SNAPREQ_ALLOW_REMOTE=1`)

  -h, --help
          Print help (see a summary with '-h')
```

## `snapreq ls`

```text
List the folders, requests and flows of a collection

Usage: snapreq ls [OPTIONS] [DIR]

Arguments:
  [DIR]
          Collection directory (default: the current one, or the nearest parent with `snapreq.toml`)

Options:
      --log-level <LOG_LEVEL>
          Internal log level for SnapRequest itself (error, warn, info, debug, trace). Overridden by the `SNAPREQ_LOG` environment variable. Default: `warn`, or `info` for `serve` (one line per API request)

  -h, --help
          Print help
```

## `snapreq import`

```text
Import requests into a new collection: cURL commands, Postman collections (v2.1, with
environments), OpenAPI 3.x, Insomnia exports, HAR recordings and Hurl files (as a flow).

Credentials found in the file (passwords, tokens, API keys, cookies) become secret
variables; their values are stored in the collection's .secrets directory, never in
collection files.

Examples:
  snapreq import shop.postman_collection.json --env dev.postman_environment.json
  snapreq import openapi.yaml --into petstore
  snapreq import - --into scratch < copied-curl.txt
  snapreq import smoke.hurl && snapreq run smoke/flow.flow.toml

Usage: snapreq import [OPTIONS] <FILE>

Arguments:
  <FILE>
          File to import (`-` reads stdin)

Options:
      --log-level <LOG_LEVEL>
          Internal log level for SnapRequest itself (error, warn, info, debug, trace). Overridden by the `SNAPREQ_LOG` environment variable. Default: `warn`, or `info` for `serve` (one line per API request)

  -o, --into <DIR>
          Directory to create; must be missing or empty (default: named after the collection)

      --format <FORMAT>
          Format of FILE (default: detected): curl, postman, openapi, insomnia, har or hurl

      --name <NAME>
          Collection name (default: from the file)

  -e, --env <FILE>
          A Postman environment file to add as an environment (repeatable)

      --json
          Print what was imported as JSON on stdout

  -h, --help
          Print help (see a summary with '-h')
```

## `snapreq new`

```text
Create a collection or a request file

Usage: snapreq new [OPTIONS] <COMMAND>

Commands:
  collection  Create a new collection in DIR
  request     Create a request file inside a collection
  help        Print this message or the help of the given subcommand(s)

Options:
      --log-level <LOG_LEVEL>
          Internal log level for SnapRequest itself (error, warn, info, debug, trace). Overridden by the `SNAPREQ_LOG` environment variable. Default: `warn`, or `info` for `serve` (one line per API request)

  -h, --help
          Print help
```

## `snapreq new collection`

```text
Create a new collection in DIR

Usage: snapreq new collection [OPTIONS] <DIR>

Arguments:
  <DIR>
          Directory to create (must not contain a collection yet)

Options:
      --log-level <LOG_LEVEL>
          Internal log level for SnapRequest itself (error, warn, info, debug, trace). Overridden by the `SNAPREQ_LOG` environment variable. Default: `warn`, or `info` for `serve` (one line per API request)

      --name <NAME>
          Collection name (default: the directory name)

  -h, --help
          Print help
```

## `snapreq new request`

```text
Create a request file inside a collection

Usage: snapreq new request [OPTIONS] <PATH> <METHOD_OR_URL>...

Arguments:
  <PATH>
          Path of the new file, e.g. `my-api/users/get-user.toml`

  <METHOD_OR_URL>...
          `[METHOD] URL`

Options:
      --log-level <LOG_LEVEL>
          Internal log level for SnapRequest itself (error, warn, info, debug, trace). Overridden by the `SNAPREQ_LOG` environment variable. Default: `warn`, or `info` for `serve` (one line per API request)

      --name <NAME>
          Display name

  -h, --help
          Print help
```

## `snapreq secret`

```text
Manage secret values (stored outside the collection, never committed)

Usage: snapreq secret [OPTIONS] <COMMAND>

Commands:
  set   Store a secret value in `.secrets/<env>.toml` (or `.secrets/shared.toml`). The value is read from a hidden prompt, or from stdin when it is not a terminal
  help  Print this message or the help of the given subcommand(s)

Options:
      --log-level <LOG_LEVEL>
          Internal log level for SnapRequest itself (error, warn, info, debug, trace). Overridden by the `SNAPREQ_LOG` environment variable. Default: `warn`, or `info` for `serve` (one line per API request)

  -h, --help
          Print help
```

## `snapreq secret set`

```text
Store a secret value in `.secrets/<env>.toml` (or `.secrets/shared.toml`). The value is read from a hidden prompt, or from stdin when it is not a terminal

Usage: snapreq secret set [OPTIONS] <NAME>

Arguments:
  <NAME>
          Variable name

Options:
  -e, --env <ENV>
          Environment the value is for (default: shared by all environments)

      --log-level <LOG_LEVEL>
          Internal log level for SnapRequest itself (error, warn, info, debug, trace). Overridden by the `SNAPREQ_LOG` environment variable. Default: `warn`, or `info` for `serve` (one line per API request)

  -c, --collection <DIR>
          Collection directory (default: the current one, or the nearest parent)

  -h, --help
          Print help
```

## `snapreq tokens`

```text
Manage cached OAuth 2.0 tokens

Usage: snapreq tokens [OPTIONS] <COMMAND>

Commands:
  clear  Delete every cached OAuth 2.0 token (sign out everywhere)
  path   Print the path of the token cache file
  help   Print this message or the help of the given subcommand(s)

Options:
      --log-level <LOG_LEVEL>
          Internal log level for SnapRequest itself (error, warn, info, debug, trace). Overridden by the `SNAPREQ_LOG` environment variable. Default: `warn`, or `info` for `serve` (one line per API request)

  -h, --help
          Print help
```

## `snapreq tokens clear`

```text
Delete every cached OAuth 2.0 token (sign out everywhere)

Usage: snapreq tokens clear [OPTIONS]

Options:
      --log-level <LOG_LEVEL>
          Internal log level for SnapRequest itself (error, warn, info, debug, trace). Overridden by the `SNAPREQ_LOG` environment variable. Default: `warn`, or `info` for `serve` (one line per API request)

  -h, --help
          Print help
```

## `snapreq tokens path`

```text
Print the path of the token cache file

Usage: snapreq tokens path [OPTIONS]

Options:
      --log-level <LOG_LEVEL>
          Internal log level for SnapRequest itself (error, warn, info, debug, trace). Overridden by the `SNAPREQ_LOG` environment variable. Default: `warn`, or `info` for `serve` (one line per API request)

  -h, --help
          Print help
```

## `snapreq user`

```text
Manage the server's accounts (for `snapreq serve` with accounts on).

Works on the server's data directory, also while the server runs. Passwords are read
from a hidden prompt, or from the first line of stdin when it is not a terminal.

Examples:
  snapreq user add ana
  echo "$PASSWORD" | snapreq user add ci-bot --data-dir /data
  snapreq user list

Usage: snapreq user [OPTIONS] <COMMAND>

Commands:
  add     Create an account
  list    List the accounts
  passwd  Set a user's password and log them out everywhere (API tokens stay valid)
  remove  Delete an account with its sessions, API tokens, history and runs
  help    Print this message or the help of the given subcommand(s)

Options:
      --log-level <LOG_LEVEL>
          Internal log level for SnapRequest itself (error, warn, info, debug, trace). Overridden by the `SNAPREQ_LOG` environment variable. Default: `warn`, or `info` for `serve` (one line per API request)

      --data-dir <DIR>
          The server's data directory (env `SNAPREQ_DATA_DIR`; default: as `snapreq serve`)

      --config <FILE>
          The server's config file (env `SNAPREQ_CONFIG`)

  -h, --help
          Print help (see a summary with '-h')
```

## `snapreq user add`

```text
Create an account

Usage: snapreq user add [OPTIONS] <NAME>

Arguments:
  <NAME>
          User name (letters, digits, `_`, `-`, `.`, `@`; case-insensitive)

Options:
      --log-level <LOG_LEVEL>
          Internal log level for SnapRequest itself (error, warn, info, debug, trace). Overridden by the `SNAPREQ_LOG` environment variable. Default: `warn`, or `info` for `serve` (one line per API request)

      --data-dir <DIR>
          The server's data directory (env `SNAPREQ_DATA_DIR`; default: as `snapreq serve`)

      --config <FILE>
          The server's config file (env `SNAPREQ_CONFIG`)

  -h, --help
          Print help
```

## `snapreq user list`

```text
List the accounts

Usage: snapreq user list [OPTIONS]

Options:
      --log-level <LOG_LEVEL>
          Internal log level for SnapRequest itself (error, warn, info, debug, trace). Overridden by the `SNAPREQ_LOG` environment variable. Default: `warn`, or `info` for `serve` (one line per API request)

      --data-dir <DIR>
          The server's data directory (env `SNAPREQ_DATA_DIR`; default: as `snapreq serve`)

      --config <FILE>
          The server's config file (env `SNAPREQ_CONFIG`)

  -h, --help
          Print help
```

## `snapreq user passwd`

```text
Set a user's password and log them out everywhere (API tokens stay valid)

Usage: snapreq user passwd [OPTIONS] <NAME>

Arguments:
  <NAME>
          

Options:
      --log-level <LOG_LEVEL>
          Internal log level for SnapRequest itself (error, warn, info, debug, trace). Overridden by the `SNAPREQ_LOG` environment variable. Default: `warn`, or `info` for `serve` (one line per API request)

      --data-dir <DIR>
          The server's data directory (env `SNAPREQ_DATA_DIR`; default: as `snapreq serve`)

      --config <FILE>
          The server's config file (env `SNAPREQ_CONFIG`)

  -h, --help
          Print help
```

## `snapreq user remove`

```text
Delete an account with its sessions, API tokens, history and runs

Usage: snapreq user remove [OPTIONS] <NAME>

Arguments:
  <NAME>
          

Options:
      --log-level <LOG_LEVEL>
          Internal log level for SnapRequest itself (error, warn, info, debug, trace). Overridden by the `SNAPREQ_LOG` environment variable. Default: `warn`, or `info` for `serve` (one line per API request)

      --data-dir <DIR>
          The server's data directory (env `SNAPREQ_DATA_DIR`; default: as `snapreq serve`)

      --config <FILE>
          The server's config file (env `SNAPREQ_CONFIG`)

  -h, --help
          Print help
```

## `snapreq audit`

```text
Show the server's audit log (logins, tokens, workspaces, members, secrets), newest first

Usage: snapreq audit [OPTIONS]

Options:
      --log-level <LOG_LEVEL>
          Internal log level for SnapRequest itself (error, warn, info, debug, trace). Overridden by the `SNAPREQ_LOG` environment variable. Default: `warn`, or `info` for `serve` (one line per API request)

  -n, --limit <LIMIT>
          How many events to show
          
          [default: 50]

      --data-dir <DIR>
          The server's data directory (env `SNAPREQ_DATA_DIR`; default: as `snapreq serve`)

      --config <FILE>
          The server's config file (env `SNAPREQ_CONFIG`)

  -h, --help
          Print help
```

## `snapreq backup`

```text
Back up the server's data: database, config and workspace in one .tar.gz.

Safe while the server runs. The secret key is left out unless --with-key: keep it
elsewhere, or sealed secret values cannot be opened after a restore.

Examples:
  snapreq backup snapreq-backup.tar.gz
  docker exec snapreq snapreq backup - > snapreq-backup.tar.gz

Usage: snapreq backup [OPTIONS] <FILE>

Arguments:
  <FILE>
          Archive to write (`-` for stdout)

Options:
      --log-level <LOG_LEVEL>
          Internal log level for SnapRequest itself (error, warn, info, debug, trace). Overridden by the `SNAPREQ_LOG` environment variable. Default: `warn`, or `info` for `serve` (one line per API request)

      --with-key
          Include the secret key (anyone with the backup can then open sealed secret values)

      --data-dir <DIR>
          The server's data directory (env `SNAPREQ_DATA_DIR`; default: as `snapreq serve`)

      --workspace <DIR>
          The server's workspace (env `SNAPREQ_WORKSPACE`; default: as `snapreq serve`)

      --config <FILE>
          The server's config file (env `SNAPREQ_CONFIG`)

  -h, --help
          Print help (see a summary with '-h')
```

## `snapreq restore`

```text
Restore a backup made with `snapreq backup` (stop the server first)

Usage: snapreq restore [OPTIONS] <FILE>

Arguments:
  <FILE>
          Archive to read (`-` for stdin)

Options:
      --force
          Replace existing data (the database, config, key and the whole workspace)

      --log-level <LOG_LEVEL>
          Internal log level for SnapRequest itself (error, warn, info, debug, trace). Overridden by the `SNAPREQ_LOG` environment variable. Default: `warn`, or `info` for `serve` (one line per API request)

      --data-dir <DIR>
          The server's data directory (env `SNAPREQ_DATA_DIR`; default: as `snapreq serve`)

      --workspace <DIR>
          The server's workspace (env `SNAPREQ_WORKSPACE`; default: as `snapreq serve`)

      --config <FILE>
          The server's config file (env `SNAPREQ_CONFIG`)

  -h, --help
          Print help
```
