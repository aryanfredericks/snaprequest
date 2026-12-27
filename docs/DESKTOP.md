# SnapRequest desktop app

The desktop app (`desktop/`, Tauri 2) shows the web UI in a native window. It starts the self-hosted server
inside the app on a free loopback port (`127.0.0.1`, without login, like `snapreq serve` on localhost) and
stops it when the app quits. Everything the web UI does works the same (see [the web UI guide](WEB.md)); ADR-039 explains
the design.

- **Data:** the same data directory as `snapreq serve` (`~/.local/share/snapreq` on Linux,
  `~/Library/Application Support/snapreq` on macOS, `%APPDATA%\snapreq` on Windows), so history, runs and the
  workspace's collections are shared. `SNAPREQ_DATA_DIR`, `SNAPREQ_WORKSPACE` and `config.toml` apply, except
  that the app always listens on a free loopback port without login.
- **Links** to other sites (docs, OAuth sign-in pages) open in the system browser.
- **Downloads** (reports, saved bodies) go to the Downloads directory; an existing name gets ` (1)`, ` (2)`, …
- **One window:** starting the app again focuses the running one.
- **Logs:** `SNAPREQ_LOG=info snapreq-desktop` prints the server address and downloads on stderr.

## Building

Needs Rust 1.92 or newer (the libraries keep MSRV 1.89; the app is a separate Cargo workspace), Node.js 24,
and the platform's webview libraries:

```sh
# Fedora
sudo dnf install webkit2gtk4.1-devel libappindicator-gtk3-devel librsvg2-devel libxdo-devel
# Debian / Ubuntu
sudo apt install libwebkit2gtk-4.1-dev libappindicator3-dev librsvg2-dev libxdo-dev
# macOS: Xcode command line tools. Windows: WebView2 (preinstalled on Windows 10/11) and MSVC.

cargo install tauri-cli --version "^2" --locked
```

```sh
cd desktop
cargo tauri dev                    # debug build; reads the web UI from web/dist (run `npm run build` in web/ first)
cargo tauri build                  # release build and installers; builds the web UI first
cargo tauri build --bundles rpm    # only some installers: deb, rpm, appimage (Linux), dmg/app, msi/nsis
```

Release builds embed the web UI. Installers are written to `desktop/target/release/bundle/`; the plain binary
is `desktop/target/release/snapreq-desktop`. `scripts/check.sh` checks the app (format, clippy, tests) when
webkit2gtk 4.1 is installed; the nightly CI job builds it on Ubuntu.
