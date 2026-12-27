//! Command-line definitions.

use std::path::PathBuf;

use clap::{ArgAction, Args, Parser, Subcommand, ValueEnum};

/// Fast, self-hosted HTTP API testing and debugging.
#[derive(Debug, Parser)]
#[command(name = "snapreq", version, about, long_about = None)]
pub(crate) struct Cli {
    /// Internal log level for SnapRequest itself (error, warn, info, debug, trace).
    /// Overridden by the `SNAPREQ_LOG` environment variable. Default: `warn`, or `info`
    /// for `serve` (one line per API request).
    #[arg(long, global = true)]
    pub log_level: Option<String>,

    #[command(subcommand)]
    pub command: Command,
}

// Parsed once per process; boxing `SendArgs` would only add noise.
#[allow(clippy::large_enum_variant)]
#[derive(Debug, Subcommand)]
pub(crate) enum Command {
    /// Send one HTTP request and show the response.
    ///
    /// Examples:
    ///   snapreq send https://httpbin.org/get
    ///   snapreq send POST https://api.example.com/users --json '{"name":"snap"}'
    ///   snapreq send PUT https://api.example.com/avatar -F image=@me.png -H 'Authorization: Bearer TOKEN'
    ///   snapreq send my-api/users/create-user.toml -e dev --var name=snap
    ///   snapreq send -c my-api users/create-user -e prod
    #[command(verbatim_doc_comment)]
    Send(SendArgs),

    /// Run a flow, a folder or a whole collection, with checks and captures.
    ///
    /// Examples:
    ///   snapreq run my-api/orders/checkout.flow.toml -e staging
    ///   snapreq run -c my-api orders/checkout --var item=sku-1
    ///   snapreq run my-api                     # every request of the collection
    ///   snapreq run -c my-api --folder users --data users.csv
    #[command(verbatim_doc_comment)]
    Run(RunArgs),

    /// Open a WebSocket, send messages and print what arrives.
    ///
    /// Sent messages are printed as `> …`, received ones as `< …` (`--format json`: one JSON
    /// object per line). Lines typed on stdin are sent when no --send or --message is given
    /// (or with -i). After everything is sent, the connection is closed once nothing has
    /// arrived for --wait seconds.
    ///
    /// Examples:
    ///   snapreq ws wss://echo.example.com/ws --send hello
    ///   snapreq ws ws://localhost:8080/chat -H 'Authorization: Bearer TOKEN' -i
    ///   snapreq ws -c my-api chat/room --message join --count 5 -e dev
    #[command(verbatim_doc_comment)]
    Ws(WsArgs),

    /// Call a gRPC method, or list and describe a server's services.
    ///
    /// Services come from server reflection, or from proto files (--proto). Messages are JSON
    /// (proto3 mapping); responses are printed as they arrive, the status on stderr. Metadata
    /// comes from -H and the auth options.
    ///
    /// Examples:
    ///   snapreq grpc localhost:50051 --list
    ///   snapreq grpc localhost:50051 shop.v1.Orders/Get -m '{"id": 7}'
    ///   snapreq grpc grpcs://api.example.com shop.v1.Orders/Upload -m '{}' -m '{}' --proto shop.proto
    ///   snapreq grpc -c my-api orders/get -e dev --describe shop.v1.Orders/Get
    #[command(verbatim_doc_comment)]
    Grpc(GrpcArgs),

    /// Fetch a GraphQL schema by introspection and print it as SDL.
    ///
    /// Sends the standard introspection query (POST) with the request's headers, auth and
    /// settings; `--format json` prints the `__schema` object instead.
    ///
    /// Examples:
    ///   snapreq introspect https://api.example.com/graphql -H 'Authorization: Bearer TOKEN'
    ///   snapreq introspect -c my-api graphql/me -e dev > schema.graphql
    #[command(verbatim_doc_comment)]
    Introspect(IntrospectArgs),

    /// Read a Server-Sent Events stream and print each event as it arrives.
    ///
    /// Events are printed in the stream's own format (`id:`, `event:`, `data:` lines;
    /// `--format json`: one JSON object per line). The stream is read until the server ends
    /// it, --max-events or --duration is reached, or Ctrl-C.
    ///
    /// Examples:
    ///   snapreq sse https://api.example.com/events --max-events 10
    ///   snapreq sse -c my-api prices/stream -e dev --duration 30 --event price
    ///   snapreq sse http://localhost:8080/feed --last-event-id 42 --format json
    #[command(verbatim_doc_comment)]
    Sse(SseArgs),

    /// Load test: send one request many times from concurrent workers and report latency
    /// percentiles, throughput, status codes and errors.
    ///
    /// Without -n or --duration, 200 requests are sent. Variables are resolved once; every
    /// request is the same. `[assert]` checks of a collection request run on every response.
    ///
    /// Examples:
    ///   snapreq bench http://localhost:8080/health -n 1000 -C 50
    ///   snapreq bench -c my-api users/list -e staging --duration 30 --rate 200
    ///   snapreq bench POST http://localhost:8080/orders --json '{"sku":1}' -n 500 --format json
    #[command(verbatim_doc_comment)]
    Bench(BenchArgs),

    /// Serve the `[[examples]]` of a collection's request files as a mock API.
    ///
    /// Each request file with examples becomes a route: its method and URL path (a leading
    /// `{{base}}` is resolved, `{{name}}` path parts match anything). Clients pick an example
    /// with `Prefer: example=NAME` or `Prefer: code=404`; otherwise `[examples.match]`
    /// conditions decide, then the first example without conditions.
    ///
    /// Examples:
    ///   snapreq mock my-api                          # http://127.0.0.1:8080
    ///   snapreq mock my-api -e staging --bind 127.0.0.1:9000 --cors
    ///   curl -H 'Prefer: example=not-found' http://127.0.0.1:8080/api/users/7
    #[command(verbatim_doc_comment)]
    Mock(MockArgs),

    /// Start the self-hosted server (API and web UI).
    ///
    /// Examples:
    ///   snapreq serve                          # http://127.0.0.1:7878
    ///   snapreq serve --bind 127.0.0.1:9000 --data-dir ./snapreq-data
    ///   snapreq serve --bind 0.0.0.0:7878          # accounts on: see `snapreq user add`
    #[command(verbatim_doc_comment)]
    Serve(ServeArgs),

    /// List the folders, requests and flows of a collection.
    Ls(LsArgs),

    /// Import requests into a new collection: cURL commands, Postman collections (v2.1, with
    /// environments), OpenAPI 3.x, Insomnia exports, HAR recordings and Hurl files (as a flow).
    ///
    /// Credentials found in the file (passwords, tokens, API keys, cookies) become secret
    /// variables; their values are stored in the collection's .secrets directory, never in
    /// collection files.
    ///
    /// Examples:
    ///   snapreq import shop.postman_collection.json --env dev.postman_environment.json
    ///   snapreq import openapi.yaml --into petstore
    ///   snapreq import - --into scratch < copied-curl.txt
    ///   snapreq import smoke.hurl && snapreq run smoke/flow.flow.toml
    #[command(verbatim_doc_comment)]
    Import(ImportArgs),

    /// Create a collection or a request file.
    #[command(subcommand)]
    New(NewCommand),

    /// Manage secret values (stored outside the collection, never committed).
    #[command(subcommand)]
    Secret(SecretCommand),

    /// Manage cached OAuth 2.0 tokens.
    #[command(subcommand)]
    Tokens(TokensCommand),

    /// Manage the server's accounts (for `snapreq serve` with accounts on).
    ///
    /// Works on the server's data directory, also while the server runs. Passwords are read
    /// from a hidden prompt, or from the first line of stdin when it is not a terminal.
    ///
    /// Examples:
    ///   snapreq user add ana
    ///   echo "$PASSWORD" | snapreq user add ci-bot --data-dir /data
    ///   snapreq user list
    #[command(verbatim_doc_comment)]
    User(UserArgs),

    /// Show the server's audit log (logins, tokens, workspaces, members, secrets), newest first.
    Audit(AuditArgs),

    /// Back up the server's data: database, config and workspace in one .tar.gz.
    ///
    /// Safe while the server runs. The secret key is left out unless --with-key: keep it
    /// elsewhere, or sealed secret values cannot be opened after a restore.
    ///
    /// Examples:
    ///   snapreq backup snapreq-backup.tar.gz
    ///   docker exec snapreq snapreq backup - > snapreq-backup.tar.gz
    #[command(verbatim_doc_comment)]
    Backup(BackupArgs),

    /// Restore a backup made with `snapreq backup` (stop the server first).
    Restore(RestoreArgs),
}

/// Where the server's state is (as for `snapreq serve`).
#[derive(Debug, Args)]
pub(crate) struct ServerDirs {
    /// The server's data directory (env `SNAPREQ_DATA_DIR`; default: as `snapreq serve`).
    #[arg(long, value_name = "DIR")]
    pub data_dir: Option<PathBuf>,

    /// The server's workspace (env `SNAPREQ_WORKSPACE`; default: as `snapreq serve`).
    #[arg(long, value_name = "DIR")]
    pub workspace: Option<PathBuf>,

    /// The server's config file (env `SNAPREQ_CONFIG`).
    #[arg(long, value_name = "FILE")]
    pub config: Option<PathBuf>,
}

#[derive(Debug, Args)]
pub(crate) struct BackupArgs {
    /// Archive to write (`-` for stdout).
    #[arg(value_name = "FILE")]
    pub file: PathBuf,

    /// Include the secret key (anyone with the backup can then open sealed secret values).
    #[arg(long)]
    pub with_key: bool,

    #[command(flatten)]
    pub dirs: ServerDirs,
}

#[derive(Debug, Args)]
pub(crate) struct RestoreArgs {
    /// Archive to read (`-` for stdin).
    #[arg(value_name = "FILE")]
    pub file: PathBuf,

    /// Replace existing data (the database, config, key and the whole workspace).
    #[arg(long)]
    pub force: bool,

    #[command(flatten)]
    pub dirs: ServerDirs,
}

#[derive(Debug, Args)]
pub(crate) struct AuditArgs {
    /// How many events to show.
    #[arg(short = 'n', long, default_value_t = 50)]
    pub limit: usize,

    /// The server's data directory (env `SNAPREQ_DATA_DIR`; default: as `snapreq serve`).
    #[arg(long, value_name = "DIR")]
    pub data_dir: Option<PathBuf>,

    /// The server's config file (env `SNAPREQ_CONFIG`).
    #[arg(long, value_name = "FILE")]
    pub config: Option<PathBuf>,
}

#[derive(Debug, Args)]
pub(crate) struct UserArgs {
    #[command(subcommand)]
    pub command: UserCommand,

    /// The server's data directory (env `SNAPREQ_DATA_DIR`; default: as `snapreq serve`).
    #[arg(long, value_name = "DIR", global = true)]
    pub data_dir: Option<PathBuf>,

    /// The server's config file (env `SNAPREQ_CONFIG`).
    #[arg(long, value_name = "FILE", global = true)]
    pub config: Option<PathBuf>,
}

#[derive(Debug, Subcommand)]
pub(crate) enum UserCommand {
    /// Create an account.
    Add {
        /// User name (letters, digits, `_`, `-`, `.`, `@`; case-insensitive).
        name: String,
    },
    /// List the accounts.
    List,
    /// Set a user's password and log them out everywhere (API tokens stay valid).
    Passwd { name: String },
    /// Delete an account with its sessions, API tokens, history and runs.
    Remove { name: String },
}

#[derive(Debug, Subcommand)]
pub(crate) enum TokensCommand {
    /// Delete every cached OAuth 2.0 token (sign out everywhere).
    Clear,
    /// Print the path of the token cache file.
    Path,
}

#[derive(Debug, Args)]
pub(crate) struct RunArgs {
    /// A flow file, a collection or folder directory, or (with `-c`, or from inside a
    /// collection) a flow or folder key. Default: the collection around the current directory.
    #[arg(value_name = "TARGET")]
    pub target: Option<String>,

    /// Collection directory; TARGET is then a flow or folder key.
    #[arg(short = 'c', long = "collection", value_name = "DIR")]
    pub collection: Option<PathBuf>,

    /// Run only the requests of this folder (`users`, `users/admin`).
    #[arg(long, value_name = "FOLDER")]
    pub folder: Option<String>,

    /// Run everything this many times (fresh captures each time).
    #[arg(short = 'n', long, value_name = "N", conflicts_with = "data")]
    pub iterations: Option<usize>,

    /// Data-driven run: one iteration per row of a CSV (header row = variable names) or
    /// JSON (array of objects) file.
    #[arg(long, value_name = "FILE")]
    pub data: Option<PathBuf>,

    /// Environment to use (`environments/<NAME>.toml`).
    #[arg(short = 'e', long = "env", value_name = "NAME")]
    pub env: Option<String>,

    /// Set a variable for the whole run, `name=value` (wins over flow and step variables).
    #[arg(long = "var", value_name = "NAME=VALUE")]
    pub vars: Vec<String>,

    /// Stop at the first failing request (flows always stop at a failing step); later
    /// iterations are skipped.
    #[arg(long)]
    pub bail: bool,

    /// Pause between requests (and flow steps), in milliseconds.
    #[arg(long, value_name = "MS")]
    pub delay: Option<u64>,

    /// Run up to N iterations (data rows) at the same time. Requests within an iteration
    /// always run in order.
    #[arg(long, value_name = "N", default_value = "1")]
    pub parallel: usize,

    /// Show every check and capture; `-vv` also the trace of a failing step with wire bytes.
    #[arg(short = 'v', long = "verbose", action = ArgAction::Count)]
    pub verbose: u8,

    /// Output format.
    #[arg(long, value_name = "FORMAT", default_value = "pretty")]
    pub format: FormatArg,

    #[arg(long, value_name = "WHEN", default_value = "auto")]
    pub color: ColorArg,

    /// Skip TLS certificate verification for every request.
    #[arg(short = 'k', long)]
    pub insecure: bool,

    /// Total time limit per request in seconds.
    #[arg(short = 't', long, value_name = "SECONDS")]
    pub timeout: Option<f64>,

    /// Value to hide in all output. Repeatable.
    #[arg(long = "secret", value_name = "VALUE")]
    pub secrets: Vec<String>,

    /// Write a report: `junit:FILE`, `html:FILE`, `json:FILE` (with full traces) or `har:FILE`
    /// (every exchange, secrets and credentials redacted). Repeatable.
    #[arg(long = "report", value_name = "FORMAT:FILE")]
    pub reports: Vec<String>,
}

/// Report formats of `snapreq run --report`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ReportFormat {
    Junit,
    Html,
    Json,
    Har,
}

#[derive(Debug, Args)]
pub(crate) struct MockArgs {
    /// The collection directory (default: the collection containing the current directory).
    #[arg(value_name = "COLLECTION")]
    pub dir: Option<PathBuf>,

    /// Environment whose variables resolve the base URL (and so the path prefix).
    #[arg(short = 'e', long = "env", value_name = "ENV")]
    pub env: Option<String>,

    /// Address to listen on.
    #[arg(long, value_name = "IP:PORT", default_value = "127.0.0.1:8080")]
    pub bind: String,

    /// Allow browsers on any origin: answer CORS preflights and add
    /// `Access-Control-Allow-Origin: *` to every response.
    #[arg(long)]
    pub cors: bool,

    /// Do not print a line for every request.
    #[arg(short = 'q', long)]
    pub quiet: bool,
}

#[derive(Debug, Args)]
pub(crate) struct ServeArgs {
    /// Address to listen on, `IP:PORT` (env `SNAPREQ_BIND`; default 127.0.0.1:7878).
    #[arg(long, value_name = "IP:PORT")]
    pub bind: Option<String>,

    /// Where the server keeps its state (env `SNAPREQ_DATA_DIR`; default: the platform
    /// data directory, e.g. ~/.local/share/snapreq).
    #[arg(long, value_name = "DIR")]
    pub data_dir: Option<PathBuf>,

    /// Directory with the collections the API serves (env `SNAPREQ_WORKSPACE`; default:
    /// `workspace/` in the data directory).
    #[arg(long, value_name = "DIR")]
    pub workspace: Option<PathBuf>,

    /// Config file (env `SNAPREQ_CONFIG`; default: `config.toml` in the data directory).
    #[arg(long, value_name = "FILE")]
    pub config: Option<PathBuf>,

    /// Who may use the server: `none` (no login) or `accounts` (env `SNAPREQ_AUTH`; default:
    /// `none` on a loopback address, `accounts` otherwise). Create accounts with `snapreq user add`.
    #[arg(long, value_name = "MODE", value_parser = ["none", "accounts"])]
    pub auth: Option<String>,

    /// Allow a non-loopback address without accounts. Anyone who can reach the server can then
    /// send requests from this machine: only do this on a trusted network (env
    /// `SNAPREQ_ALLOW_REMOTE=1`).
    #[arg(long)]
    pub allow_remote: bool,
}

#[derive(Debug, Args)]
pub(crate) struct ImportArgs {
    /// File to import (`-` reads stdin).
    #[arg(value_name = "FILE")]
    pub file: PathBuf,
    /// Directory to create; must be missing or empty (default: named after the collection).
    #[arg(long, short = 'o', value_name = "DIR")]
    pub into: Option<PathBuf>,
    /// Format of FILE (default: detected): curl, postman, openapi, insomnia, har or hurl.
    #[arg(long, value_name = "FORMAT")]
    pub format: Option<String>,
    /// Collection name (default: from the file).
    #[arg(long)]
    pub name: Option<String>,
    /// A Postman environment file to add as an environment (repeatable).
    #[arg(long = "env", short = 'e', value_name = "FILE")]
    pub envs: Vec<PathBuf>,
    /// Print what was imported as JSON on stdout.
    #[arg(long)]
    pub json: bool,
}

#[derive(Debug, Args)]
pub(crate) struct LsArgs {
    /// Collection directory (default: the current one, or the nearest parent with `snapreq.toml`).
    #[arg(value_name = "DIR")]
    pub dir: Option<PathBuf>,
}

#[derive(Debug, Subcommand)]
pub(crate) enum NewCommand {
    /// Create a new collection in DIR.
    Collection {
        /// Directory to create (must not contain a collection yet).
        dir: PathBuf,
        /// Collection name (default: the directory name).
        #[arg(long)]
        name: Option<String>,
    },
    /// Create a request file inside a collection.
    Request {
        /// Path of the new file, e.g. `my-api/users/get-user.toml`.
        path: PathBuf,
        /// `[METHOD] URL`.
        #[arg(value_name = "METHOD_OR_URL", num_args = 1..=2, required = true)]
        target: Vec<String>,
        /// Display name.
        #[arg(long)]
        name: Option<String>,
    },
}

#[derive(Debug, Subcommand)]
pub(crate) enum SecretCommand {
    /// Store a secret value in `.secrets/<env>.toml` (or `.secrets/shared.toml`).
    /// The value is read from a hidden prompt, or from stdin when it is not a terminal.
    Set {
        /// Variable name.
        name: String,
        /// Environment the value is for (default: shared by all environments).
        #[arg(short = 'e', long = "env")]
        env: Option<String>,
        /// Collection directory (default: the current one, or the nearest parent).
        #[arg(short = 'c', long = "collection", value_name = "DIR")]
        collection: Option<PathBuf>,
    },
}

#[derive(Debug, Args)]
pub(crate) struct GrpcArgs {
    /// A request message as JSON (`@file.json` reads a file); repeat for client streaming.
    #[arg(
        short = 'm',
        long = "message",
        value_name = "JSON",
        help_heading = "gRPC"
    )]
    pub messages: Vec<String>,

    /// The method (`package.Service/Method`), for collection requests (replaces the file's).
    #[arg(long, value_name = "METHOD", help_heading = "gRPC")]
    pub rpc: Option<String>,

    /// List the services and their methods.
    #[arg(long, help_heading = "gRPC", conflicts_with = "describe")]
    pub list: bool,

    /// Describe a service, method or message (methods: with a JSON template of the input).
    #[arg(long, value_name = "NAME", help_heading = "gRPC")]
    pub describe: Option<String>,

    /// A proto file describing the services (instead of server reflection). Repeatable.
    #[arg(long = "proto", value_name = "FILE", help_heading = "gRPC")]
    pub protos: Vec<PathBuf>,

    /// An import path for the proto files. Repeatable.
    #[arg(
        short = 'I',
        long = "import-path",
        value_name = "DIR",
        help_heading = "gRPC"
    )]
    pub import_paths: Vec<PathBuf>,

    #[command(flatten)]
    pub request: SendArgs,
}

#[derive(Debug, Args)]
pub(crate) struct IntrospectArgs {
    #[command(flatten)]
    pub request: SendArgs,
}

#[derive(Debug, Args)]
pub(crate) struct SseArgs {
    /// Stop after this many events.
    #[arg(
        short = 'n',
        long = "max-events",
        value_name = "N",
        help_heading = "Events"
    )]
    pub max_events: Option<usize>,

    /// Stop after this many seconds.
    #[arg(long, value_name = "SECONDS", help_heading = "Events")]
    pub duration: Option<f64>,

    /// Resume a stream: send `Last-Event-ID`.
    #[arg(long = "last-event-id", value_name = "ID", help_heading = "Events")]
    pub last_event_id: Option<String>,

    /// Only print (and count) events of this type. Repeatable.
    #[arg(long = "event", value_name = "TYPE", help_heading = "Events")]
    pub event: Vec<String>,

    #[command(flatten)]
    pub request: SendArgs,
}

#[derive(Debug, Args)]
pub(crate) struct BenchArgs {
    /// Requests sent at the same time (workers).
    #[arg(
        short = 'C',
        long,
        value_name = "N",
        default_value_t = 10,
        help_heading = "Load"
    )]
    pub concurrency: usize,

    /// Stop after this many requests (default 200 unless --duration is given).
    #[arg(short = 'n', long, value_name = "N", help_heading = "Load")]
    pub requests: Option<u64>,

    /// Stop after this many seconds; requests still in flight are abandoned.
    #[arg(long, value_name = "SECONDS", help_heading = "Load")]
    pub duration: Option<f64>,

    /// Send at most this many requests per second, across all workers.
    #[arg(long, value_name = "PER_SECOND", help_heading = "Load")]
    pub rate: Option<f64>,

    /// With --rate, measure latency from when each request was due, not from when it was
    /// sent, so a server falling behind shows in the percentiles.
    #[arg(long, requires = "rate", help_heading = "Load")]
    pub latency_correction: bool,

    #[command(flatten)]
    pub request: SendArgs,
}

#[derive(Debug, Args)]
pub(crate) struct WsArgs {
    /// Send this text message once connected. Repeatable.
    #[arg(
        short = 'm',
        long = "send",
        value_name = "TEXT",
        help_heading = "WebSocket"
    )]
    pub send: Vec<String>,

    /// Send a saved message of the request file (`[[websocket.messages]]`) by name, before
    /// the --send ones; `all` sends every saved message. Repeatable.
    #[arg(long = "message", value_name = "NAME", help_heading = "WebSocket")]
    pub saved: Vec<String>,

    /// Offer this subprotocol (replaces the request file's). Repeatable.
    #[arg(long = "subprotocol", value_name = "NAME", help_heading = "WebSocket")]
    pub subprotocols: Vec<String>,

    /// Also send each line read from stdin.
    #[arg(short = 'i', long, help_heading = "WebSocket")]
    pub interactive: bool,

    /// Close after receiving this many text or binary messages.
    #[arg(short = 'n', long, value_name = "N", help_heading = "WebSocket")]
    pub count: Option<usize>,

    /// Once everything is sent, close after this many seconds without a message
    /// (`0`: wait until the server closes).
    #[arg(
        long,
        value_name = "SECONDS",
        default_value = "2",
        help_heading = "WebSocket"
    )]
    pub wait: f64,

    #[command(flatten)]
    pub request: SendArgs,
}

#[derive(Debug, Args)]
pub(crate) struct SendArgs {
    /// `[METHOD] URL`, a request file (`dir/req.toml`), or a request key with `-c`.
    /// The method defaults to GET, or POST when a body is given.
    #[arg(value_name = "TARGET", num_args = 1..=2, required = true)]
    pub target: Vec<String>,

    // --- Collection --------------------------------------------------------------
    /// Collection directory; TARGET is then a request key such as `users/create-user`.
    #[arg(
        short = 'c',
        long = "collection",
        value_name = "DIR",
        help_heading = "Collection"
    )]
    pub collection: Option<PathBuf>,

    /// Environment to use (`environments/<NAME>.toml`).
    #[arg(
        short = 'e',
        long = "env",
        value_name = "NAME",
        help_heading = "Collection"
    )]
    pub env: Option<String>,

    /// Do not run the request file's `[assert]` checks.
    #[arg(long = "no-assert", help_heading = "Collection")]
    pub no_assert: bool,

    /// Set a variable for this run, `name=value` (highest precedence). Repeatable.
    #[arg(long = "var", value_name = "NAME=VALUE", help_heading = "Collection")]
    pub vars: Vec<String>,

    // --- Auth --------------------------------------------------------------------
    /// Basic auth, `USER[:PASSWORD]`. Without a password you are asked for one
    /// (on a terminal), which keeps it out of the shell history.
    #[arg(
        short = 'u',
        long = "user",
        value_name = "USER[:PASSWORD]",
        help_heading = "Auth",
        conflicts_with_all = ["bearer", "api_key", "no_auth"]
    )]
    pub user: Option<String>,

    /// Use Digest auth with the `-u` credentials instead of Basic.
    #[arg(long, requires = "user", help_heading = "Auth")]
    pub digest: bool,

    /// Bearer token auth (`Authorization: Bearer TOKEN`).
    #[arg(
        long,
        value_name = "TOKEN",
        help_heading = "Auth",
        conflicts_with_all = ["api_key", "no_auth"]
    )]
    pub bearer: Option<String>,

    /// API key auth, `NAME=VALUE`; sent as a header unless `--api-key-in query`.
    #[arg(
        long = "api-key",
        value_name = "NAME=VALUE",
        help_heading = "Auth",
        conflicts_with = "no_auth"
    )]
    pub api_key: Option<String>,

    /// Where `--api-key` goes.
    #[arg(
        long = "api-key-in",
        value_name = "WHERE",
        default_value = "header",
        requires = "api_key",
        help_heading = "Auth"
    )]
    pub api_key_in: ApiKeyInArg,

    /// OAuth 2.0 with this grant; needs `--token-url` and `--client-id`. The password grant
    /// takes the user's credentials from `-u`. Tokens are cached and refreshed (see
    /// `snapreq tokens`).
    #[arg(
        long = "oauth2",
        value_name = "GRANT",
        help_heading = "Auth",
        conflicts_with_all = ["bearer", "api_key", "no_auth", "digest"]
    )]
    pub oauth2: Option<OAuth2GrantArg>,

    /// OAuth 2.0 token endpoint.
    #[arg(
        long = "token-url",
        value_name = "URL",
        requires = "oauth2",
        help_heading = "Auth"
    )]
    pub token_url: Option<String>,

    /// OAuth 2.0 authorization endpoint (authorization code grant).
    #[arg(
        long = "auth-url",
        value_name = "URL",
        requires = "oauth2",
        help_heading = "Auth"
    )]
    pub auth_url: Option<String>,

    /// OAuth 2.0 client id.
    #[arg(
        long = "client-id",
        value_name = "ID",
        requires = "oauth2",
        help_heading = "Auth"
    )]
    pub client_id: Option<String>,

    /// OAuth 2.0 client secret (omit for public clients).
    #[arg(
        long = "client-secret",
        value_name = "SECRET",
        requires = "oauth2",
        help_heading = "Auth"
    )]
    pub client_secret: Option<String>,

    /// OAuth 2.0 scopes, space-separated.
    #[arg(
        long = "scope",
        value_name = "SCOPES",
        requires = "oauth2",
        help_heading = "Auth"
    )]
    pub scope: Option<String>,

    /// Loopback redirect URI for the authorization code grant
    /// (default `http://127.0.0.1:<random port>/callback`).
    #[arg(
        long = "redirect-uri",
        value_name = "URI",
        requires = "oauth2",
        help_heading = "Auth"
    )]
    pub redirect_uri: Option<String>,

    /// AWS Signature V4 for `REGION/SERVICE` (for example `eu-west-1/s3`). Credentials come
    /// from `AWS_ACCESS_KEY_ID`, `AWS_SECRET_ACCESS_KEY` and optionally `AWS_SESSION_TOKEN`.
    #[arg(
        long = "aws-sigv4",
        value_name = "REGION/SERVICE",
        help_heading = "Auth",
        conflicts_with_all = ["user", "bearer", "api_key", "no_auth", "oauth2"]
    )]
    pub aws_sigv4: Option<String>,

    /// Send no auth, even if the collection or folder defines one.
    #[arg(long = "no-auth", help_heading = "Auth")]
    pub no_auth: bool,

    // --- Request -----------------------------------------------------------------
    /// Request header, `Name: value`. Repeatable.
    #[arg(
        short = 'H',
        long = "header",
        value_name = "HEADER",
        help_heading = "Request"
    )]
    pub headers: Vec<String>,

    /// Query parameter, `name=value`. Repeatable.
    #[arg(
        short = 'q',
        long = "query",
        value_name = "NAME=VALUE",
        help_heading = "Request"
    )]
    pub query: Vec<String>,

    /// Raw body text, or `@path` to send a file.
    #[arg(
        short = 'd',
        long = "data",
        value_name = "BODY",
        group = "body",
        help_heading = "Request"
    )]
    pub data: Option<String>,

    /// JSON body text, or `@path` to send a JSON file. Sets `Content-Type: application/json`.
    #[arg(long, value_name = "JSON", group = "body", help_heading = "Request")]
    pub json: Option<String>,

    /// URL-encoded form field, `name=value`. Repeatable.
    #[arg(
        long = "form",
        value_name = "NAME=VALUE",
        group = "body",
        help_heading = "Request"
    )]
    pub form: Vec<String>,

    /// Multipart field, `name=value` or `name=@path[;type=mime]`. Repeatable.
    #[arg(
        short = 'F',
        long = "multipart",
        value_name = "FIELD",
        group = "body",
        help_heading = "Request"
    )]
    pub multipart: Vec<String>,

    /// Send this file as the raw body.
    #[arg(long, value_name = "PATH", group = "body", help_heading = "Request")]
    pub file: Option<PathBuf>,

    /// A GraphQL query (`@file.graphql` reads a file); sent as JSON, with POST unless a
    /// method is given.
    #[arg(long, value_name = "QUERY", group = "body", help_heading = "Request")]
    pub graphql: Option<String>,

    /// GraphQL variables, a JSON object (`@file.json` reads a file).
    #[arg(
        long,
        value_name = "JSON",
        requires = "graphql",
        help_heading = "Request"
    )]
    pub variables: Option<String>,

    /// The GraphQL operation to run, when the query has several.
    #[arg(
        long,
        value_name = "NAME",
        requires = "graphql",
        help_heading = "Request"
    )]
    pub operation: Option<String>,

    // --- Connection ---------------------------------------------------------------
    /// Total time limit in seconds (0 = none). Default 30.
    #[arg(
        short = 't',
        long,
        value_name = "SECONDS",
        allow_negative_numbers = true,
        help_heading = "Connection"
    )]
    pub timeout: Option<f64>,

    /// Connection time limit in seconds (DNS + TCP + TLS; 0 = none). Default 10.
    #[arg(
        long,
        value_name = "SECONDS",
        allow_negative_numbers = true,
        help_heading = "Connection"
    )]
    pub connect_timeout: Option<f64>,

    /// Use HTTP/1.1 only.
    #[arg(
        long = "http1.1",
        conflicts_with = "http2",
        help_heading = "Connection"
    )]
    pub http1: bool,

    /// Require HTTP/2 (ALPN for HTTPS, prior knowledge for plain HTTP).
    #[arg(long = "http2", help_heading = "Connection")]
    pub http2: bool,

    /// Proxy URL (`http://`, `socks5://`, `socks5h://`), `direct`, or `env` (default).
    #[arg(short = 'x', long, value_name = "PROXY", help_heading = "Connection")]
    pub proxy: Option<String>,

    /// Pin a host to addresses: `host:port:addr[,addr]` (port may be `*`). Repeatable.
    #[arg(long, value_name = "HOST:PORT:ADDR", help_heading = "Connection")]
    pub resolve: Vec<String>,

    /// Do not follow redirects.
    #[arg(long, help_heading = "Connection")]
    pub no_follow: bool,

    /// Maximum number of redirects to follow. Default 10.
    #[arg(long, value_name = "N", help_heading = "Connection")]
    pub max_redirs: Option<u32>,

    /// Do not ask for or decode compressed responses.
    #[arg(long, help_heading = "Connection")]
    pub no_decompress: bool,

    /// Do not send or store cookies.
    #[arg(long, help_heading = "Connection")]
    pub no_cookies: bool,

    // --- TLS -----------------------------------------------------------------------
    /// Skip certificate verification (insecure). The trace still says what would have failed.
    #[arg(short = 'k', long, help_heading = "TLS")]
    pub insecure: bool,

    /// Extra CA certificates to trust (PEM file).
    #[arg(long, value_name = "PATH", help_heading = "TLS")]
    pub cacert: Option<PathBuf>,

    /// Client certificate for mutual TLS (PEM). Use with `--key`.
    #[arg(long, value_name = "PATH", requires = "key", help_heading = "TLS")]
    pub cert: Option<PathBuf>,

    /// Private key for `--cert` (PEM).
    #[arg(long, value_name = "PATH", requires = "cert", help_heading = "TLS")]
    pub key: Option<PathBuf>,

    /// Lowest TLS version allowed.
    #[arg(long, value_name = "VERSION", help_heading = "TLS")]
    pub tls_min: Option<TlsVersionArg>,

    /// Highest TLS version allowed.
    #[arg(long, value_name = "VERSION", help_heading = "TLS")]
    pub tls_max: Option<TlsVersionArg>,

    // --- Output --------------------------------------------------------------------
    /// More detail: `-v` request and timings, `-vv` full trace and raw wire bytes.
    #[arg(short = 'v', long = "verbose", action = ArgAction::Count, help_heading = "Output")]
    pub verbose: u8,

    /// What to print: `H` request headers, `B` request body, `h` response status and headers,
    /// `b` response body, `m` timings and sizes, `t` timing waterfall.
    /// Default `hb` on a terminal, `b` when piped.
    #[arg(
        short = 'p',
        long = "print",
        value_name = "PARTS",
        help_heading = "Output"
    )]
    pub print: Option<String>,

    /// Output format: `pretty` for people, `json` for one machine-readable document on stdout.
    #[arg(
        long,
        value_name = "FORMAT",
        default_value = "pretty",
        help_heading = "Output"
    )]
    pub format: FormatArg,

    /// Save the (decoded) response body to FILE instead of printing it. Overwrites FILE.
    #[arg(
        short = 'o',
        long = "output",
        value_name = "FILE",
        help_heading = "Output"
    )]
    pub output: Option<PathBuf>,

    /// Print the request as code instead of sending it: curl, python, javascript, go or rust.
    /// Secret values are read from environment variables (SNAPREQ_SECRET_<NAME>) in the
    /// code, never written into it.
    #[arg(long, value_name = "FORMAT", help_heading = "Output")]
    pub export: Option<String>,

    /// When to use colors.
    #[arg(
        long,
        value_name = "WHEN",
        default_value = "auto",
        help_heading = "Output"
    )]
    pub color: ColorArg,

    /// Exit with code 4 when the response status is 400 or higher.
    #[arg(short = 'f', long, help_heading = "Output")]
    pub fail: bool,

    /// Value to hide in all output (for example a token). Repeatable.
    #[arg(long = "secret", value_name = "VALUE", help_heading = "Output")]
    pub secrets: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub(crate) enum OAuth2GrantArg {
    ClientCredentials,
    Password,
    AuthorizationCode,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub(crate) enum ApiKeyInArg {
    Header,
    Query,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub(crate) enum TlsVersionArg {
    #[value(name = "1.2")]
    Tls12,
    #[value(name = "1.3")]
    Tls13,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub(crate) enum ColorArg {
    /// Colors on a terminal, unless `NO_COLOR` is set.
    Auto,
    Always,
    Never,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub(crate) enum FormatArg {
    Pretty,
    Json,
}
