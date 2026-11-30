# Packaging — mobile & server

| Target | Where | Status |
|---|---|---|
| **PWA** (Android/iOS/desktop, offline) | `app/` ← `python3 web/build-pwa.py`; served at https://veriga.chiuta.ro/app/ | tested: Chromium, service worker + offline reload |
| **Termux** (Android CLI) | `termux/install.sh` (SHA-256-verified) | script syntax-checked only; not run on a device |
| **Docker / GHCR** (amd64+arm64, non-root, scratch) | `../Dockerfile`, `docker/Dockerfile.release`, `docker/docker-compose.yml` | built and smoke-tested in CI; published on release tags |
| **systemd** (oneshot + timer, hardened) | `systemd/` | `systemd-analyze verify` in CI |
| **.deb / .rpm** (amd64+arm64) | `deb/build.sh` | `.deb` installed in CI; `.rpm` inspected only |
| **Kubernetes** CronJob | `k8s/cronjob.yaml` | YAML-parsed in CI; not applied to a cluster |
| **GitHub Actions** workflow (CI link check: checksum-verified binary, exit code, HTML/JSON/SARIF reports) | `github-actions/veriga-links.yml` | YAML-parsed; the download + verify + run steps were tried by hand with the v1.5.1 release binary; **the workflow itself was not run on GitHub** |
| **WordPress** plugin (WP ≥ 6.2, tested up to 7.1.4, PHP ≥ 7.4) | `wordpress/veriga-link-checker/` ← `python3 wordpress/build.py` (ZIP in `dist/`) | PHP-linted; logic tested with WP stubs against the real binary (`wordpress/tests/`) in CI; **not yet run inside a live WordPress** |
| **YunoHost** (package format v2) | `yunohost/` | structure checked (`yunohost/check.py`); **`package_check` not yet run on a live YunoHost** |

A native Android APK is **not** provided: use the PWA (install from the browser menu) or Termux.

## After publishing a release

`python3 packaging/release-sync.py vX.Y.Z` copies the real values of the published release into the repo: the SHA-256 sums in `yunohost/manifest.toml` and the file sizes in the website's download list (then it regenerates the language pages and their CSP hashes). `--check` only reports what would change. Run it from the commit that was released, review `git diff`, then commit. It reads the public GitHub API and writes nothing to GitHub.
