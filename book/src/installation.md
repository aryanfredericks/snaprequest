# Installation

SnapRequest runs on Linux, macOS and Windows. The `snapreq` binary contains the CLI, the server and the web
UI; the desktop app is a separate download.

## From source

Needs Rust 1.89 or newer ([rustup.rs](https://rustup.rs)) and, for the web UI, Node.js 24.

```sh
git clone https://github.com/aryanfredericks/snaprequest.git
cd snaprequest
npm --prefix web ci && npm --prefix web run build   # the web UI, embedded into the binary
cargo install --path crates/snapreq-cli --locked     # installs `snapreq` into ~/.cargo/bin
snapreq --version
```

Without the web UI build, the CLI works fully and `snapreq serve` serves the API with a page explaining how
to build the UI.

## Docker

```sh
docker build -t snapreq .
docker run -d -p 7878:7878 -v snapreq-data:/data snapreq
```

The image runs `snapreq serve` as a non-root user; see [Self-hosting the server](SERVER.md) and the
`docker-compose.yml` in the repository.

## Desktop app

Build it from `desktop/` with Tauri (see [The desktop app](DESKTOP.md)); it produces `.deb`, `.rpm` and
AppImage packages on Linux, `.dmg` on macOS and `.msi` on Windows.

## Checking the installation

```sh
snapreq send https://example.com -v
```

prints the timing trace and waterfall of a request to `example.com`.
