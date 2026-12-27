# Installation

SnapRequest runs on Linux, macOS and Windows. The `snapreq` binary contains the CLI, the server and the web
UI; the desktop app is a separate download. Every release is on the
[releases page](https://github.com/aryanfredericks/snaprequest/releases) with checksums.

## Installer scripts

```sh
# Linux and macOS
curl -LsSf https://github.com/aryanfredericks/snaprequest/releases/latest/download/snapreq-installer.sh | sh
```

```powershell
# Windows (PowerShell)
powershell -ExecutionPolicy Bypass -c "irm https://github.com/aryanfredericks/snaprequest/releases/latest/download/snapreq-installer.ps1 | iex"
```

Both install `snapreq` into `~/.cargo/bin` (created if needed) and say how to add it to `PATH`. Prebuilt
binaries: Linux x86_64 and aarch64 (glibc 2.35 or newer), macOS Apple Silicon and Intel, Windows x86_64.

## Package managers

```sh
brew install aryanfredericks/tap/snapreq     # Homebrew (macOS, Linux)
yay -S snapreq-bin                           # Arch Linux (AUR)
scoop bucket add snapreq https://github.com/aryanfredericks/scoop-bucket
scoop install snapreq/snapreq                # Windows (Scoop)
cargo install --locked snapreq               # from crates.io, built on your machine
```

`cargo install` needs Rust 1.89 or newer; the published crate includes the built web UI.

## Docker

```sh
docker run -d -p 127.0.0.1:7878:7878 -v snapreq-data:/data ghcr.io/aryanfredericks/snaprequest:1
```

The image runs `snapreq serve` as a non-root user; see [Self-hosting the server](SERVER.md) and the
`docker-compose.yml` in the repository.

## Desktop app

Installers are attached to each release: `.deb`, `.rpm` and AppImage for Linux, `.dmg` for macOS, `.msi`
and `.exe` for Windows. See [The desktop app](DESKTOP.md).

## From source

Needs Rust 1.89 or newer ([rustup.rs](https://rustup.rs)) and, for the web UI, Node.js 24.

```sh
git clone https://github.com/aryanfredericks/snaprequest.git
cd snaprequest
npm --prefix web ci && npm --prefix web run build   # the web UI, embedded into the binary
cargo install --path crates/snapreq-cli --locked     # installs `snapreq` into ~/.cargo/bin
```

Without the web UI build, the CLI works fully and `snapreq serve` serves the API with a page explaining how
to build the UI.

## Checking the installation

```sh
snapreq --version
snapreq send https://example.com -v
```

The second command prints the timing trace and waterfall of a request to `example.com`.
