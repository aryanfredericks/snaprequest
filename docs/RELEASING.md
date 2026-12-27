# Releasing SnapRequest

How a version is released (ADR-040). Everything is driven by pushing a `vX.Y.Z` tag; a few channels need a
one-time setup and a manual step.

## What a tag does

| Workflow | Produces |
|---|---|
| `release.yml` (cargo-dist, generated from `dist-workspace.toml`) | The GitHub release: `snapreq` archives for Linux (x86_64, aarch64), macOS (Apple Silicon, Intel) and Windows, checksums, `snapreq-installer.sh` / `.ps1`, the Homebrew formula `snapreq.rb` and the source tarball. Release binaries embed the web UI (`.github/build-setup.yml`). |
| `desktop-release.yml` (after `release.yml` succeeds) | Desktop installers attached to the same release: deb, rpm, AppImage, dmg (universal), msi and nsis. |
| `docker-publish.yml` | `ghcr.io/aryanfredericks/snaprequest:{X.Y.Z, X.Y, X}`; also Docker Hub when `DOCKERHUB_USERNAME` and `DOCKERHUB_TOKEN` secrets exist. |

`dist plan` shows what a tag would build. After editing `dist-workspace.toml`, run `dist generate`
(`dist generate --check` fails when `release.yml` is out of date; `scripts/check.sh` runs it).

## Steps

1. Update the version in `Cargo.toml` (`[workspace.package]` and the internal crates in
   `[workspace.dependencies]`), `desktop/Cargo.toml` and `desktop/tauri.conf.json`; run `cargo check` to
   update `Cargo.lock` and `desktop/Cargo.lock`.
2. Update `CHANGELOG.md` (`git cliff --unreleased --tag vX.Y.Z --prepend CHANGELOG.md`, then edit).
3. `scripts/check.sh` passes; commit `release: vX.Y.Z`.
4. `git tag -a vX.Y.Z -m "SnapRequest X.Y.Z" && git push origin main vX.Y.Z`.
5. When the workflows are done:
   - crates.io: `scripts/publish-crates.sh` (dry run), then `scripts/publish-crates.sh --publish`.
   - AUR and Scoop: `scripts/package-manifests.sh X.Y.Z` writes `target/packaging/aur/PKGBUILD` and
     `target/packaging/scoop/snapreq.json`; push them to the `snapreq-bin` AUR repository (with
     `makepkg --printsrcinfo > .SRCINFO`) and to the `scoop-bucket` repository.
   - User guide: Actions → User guide → Run workflow, with "deploy" ticked.

## One-time setup

- **Homebrew:** create `aryanfredericks/homebrew-tap`, add a `HOMEBREW_TAP_TOKEN` secret (a token with
  write access to it) and add `"homebrew"` to `publish-jobs` in `dist-workspace.toml`, then `dist generate`.
  Until then, the formula is attached to each release and can be copied to the tap by hand.
- **Scoop:** create `aryanfredericks/scoop-bucket` with a `bucket/` directory.
- **AUR:** an AUR account with an SSH key; create the `snapreq-bin` package on first push.
- **crates.io:** `cargo login` with an API token.
- **GHCR:** after the first push, make the `snaprequest` package public in the GitHub package settings.
- **GitHub Pages:** Settings → Pages → Source: GitHub Actions.
