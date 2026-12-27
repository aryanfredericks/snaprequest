//! Chooses the web UI folder to embed (ADR-021, ADR-040): `ui/` inside the crate when it was
//! packaged with one (crates.io), otherwise `web/dist` of the repository.

use std::path::PathBuf;

fn main() {
    let manifest = PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").unwrap_or_default());
    let packaged = manifest.join("ui");
    let dir = if packaged.join("index.html").is_file() {
        packaged
    } else {
        manifest.join("../../web/dist")
    };
    println!("cargo:rerun-if-changed={}", dir.display());
    println!("cargo:rerun-if-changed={}", manifest.join("ui").display());
    println!("cargo:rustc-env=SNAPREQ_UI_DIR={}", dir.display());
}
