//! SnapRequest desktop app (PLAN P10.7, ADR-039).
//!
//! Starts the self-hosted server in-process on a free loopback port, without login (as
//! `snapreq serve` does on localhost), and shows its web UI in a native window. Links to other
//! sites open in the system browser; downloads go to the Downloads directory. A second launch
//! focuses the running window instead of starting another server.

// No console window on Windows release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::sync::Mutex;

use tauri::webview::{DownloadEvent, NewWindowResponse};
use tauri::{Manager, RunEvent, WebviewUrl, WebviewWindowBuilder};
use tauri_plugin_opener::OpenerExt;
use tokio::sync::oneshot;
use tracing_subscriber::EnvFilter;
use url::Url;

/// Stops the embedded server when the app exits.
#[derive(Default)]
struct ServerStop(Mutex<Option<oneshot::Sender<()>>>);

/// The server's configuration: the platform data directory shared with `snapreq serve`, a free
/// loopback port, no login.
fn server_config() -> Result<snapreq_server::Config, String> {
    let env = |k: &str| std::env::var(k).ok();
    let overrides = snapreq_server::Overrides {
        bind: Some("127.0.0.1:0".into()),
        data_dir: None,
        workspace: None,
        config_file: None,
        allow_remote: false,
        auth: Some("none".into()),
    };
    snapreq_server::Config::load(
        &overrides,
        env,
        snapreq_server::config::default_data_dir(env),
    )
    .map_err(|e| e.to_string())
}

/// Whether `url` belongs to the embedded server (the app's own pages and API).
fn is_local(url: &Url, origin: &Url) -> bool {
    url.origin() == origin.origin() || matches!(url.scheme(), "blob" | "data" | "about")
}

/// Pages of other sites open in the system browser, never inside the app.
fn open_outside<R: tauri::Runtime>(app: &tauri::AppHandle<R>, url: &Url) {
    if matches!(url.scheme(), "http" | "https" | "mailto") {
        if let Err(e) = app.opener().open_url(url.as_str(), None::<&str>) {
            tracing::warn!(%url, error = %e, "cannot open the link in the browser");
        }
    } else {
        tracing::warn!(%url, "not opening a link with this scheme");
    }
}

fn setup(app: &mut tauri::App) -> Result<(), Box<dyn std::error::Error>> {
    let config = server_config()?;
    let data_dir = config.data_dir.clone();
    let server = tauri::async_runtime::block_on(snapreq_server::Server::bind(config))?;
    let addr = server.local_addr()?;
    let origin = Url::parse(&format!("http://{addr}/"))?;
    tracing::info!(%addr, data = %data_dir.display(), "embedded server started");

    let (stop_tx, stop_rx) = oneshot::channel::<()>();
    if let Ok(mut slot) = app.state::<ServerStop>().0.lock() {
        *slot = Some(stop_tx);
    }
    let handle = app.handle().clone();
    tauri::async_runtime::spawn(async move {
        let stopped = async {
            let _ = stop_rx.await;
        };
        if let Err(e) = server.run(stopped).await {
            tracing::error!(error = %e, "the embedded server stopped");
            handle.exit(1);
        }
    });

    let (nav_app, nav_origin) = (app.handle().clone(), origin.clone());
    let (win_app, win_origin) = (app.handle().clone(), origin.clone());
    WebviewWindowBuilder::new(app, "main", WebviewUrl::External(origin))
        .title("SnapRequest")
        .inner_size(1360.0, 860.0)
        .min_inner_size(820.0, 520.0)
        .on_navigation(move |url| {
            if is_local(url, &nav_origin) {
                return true;
            }
            open_outside(&nav_app, url);
            false
        })
        .on_new_window(move |url, _features| {
            if is_local(&url, &win_origin) {
                NewWindowResponse::Allow
            } else {
                open_outside(&win_app, &url);
                NewWindowResponse::Deny
            }
        })
        .on_download(|_webview, event| {
            match event {
                // The destination is already the Downloads directory, with a unique file name.
                DownloadEvent::Requested { url, destination } => {
                    tracing::info!(%url, to = %destination.display(), "download started");
                }
                DownloadEvent::Finished { url, path, success } => {
                    tracing::info!(%url, ?path, success, "download finished");
                }
                _ => {}
            }
            true
        })
        .build()?;
    Ok(())
}

fn main() {
    let filter = EnvFilter::try_from_env("SNAPREQ_LOG").unwrap_or_else(|_| EnvFilter::new("warn"));
    tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_writer(std::io::stderr)
        .init();

    let app = tauri::Builder::default()
        // First, so a second launch exits before it starts anything.
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.unminimize();
                let _ = window.show();
                let _ = window.set_focus();
            }
        }))
        .plugin(tauri_plugin_opener::init())
        .manage(ServerStop::default())
        .setup(setup)
        .build(tauri::generate_context!());
    let app = match app {
        Ok(app) => app,
        Err(e) => {
            eprintln!("error: cannot start SnapRequest: {e}");
            std::process::exit(1);
        }
    };
    app.run(|app, event| {
        if let RunEvent::Exit = event
            && let Ok(mut slot) = app.state::<ServerStop>().0.lock()
            && let Some(stop) = slot.take()
        {
            let _ = stop.send(());
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn local_and_outside_links() {
        let origin = Url::parse("http://127.0.0.1:41234/").unwrap();
        let local = |u: &str| is_local(&Url::parse(u).unwrap(), &origin);
        assert!(local("http://127.0.0.1:41234/api/v1/runs/1/report/html"));
        assert!(local("blob:http://127.0.0.1:41234/5f1c"));
        assert!(!local("http://127.0.0.1:9999/"));
        assert!(!local("http://localhost:41234/"));
        assert!(!local("https://github.com/aryanfredericks/snaprequest"));
    }

    #[test]
    fn server_config_is_loopback_without_login() {
        let config = server_config().unwrap();
        assert!(config.bind.ip().is_loopback(), "{:?}", config.bind);
        assert_eq!(config.bind.port(), 0);
    }
}
