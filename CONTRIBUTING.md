# Contributing to GL1F0

Use Windows x64, stable Rust (MSVC), the Visual Studio C++ Build Tools, Windows SDK and Python 3.11 or newer. Run from the repository root.

```powershell
cargo fmt --all --check
cargo clippy --locked --workspace --all-features --all-targets -- -D warnings
cargo test --locked --release --workspace --all-features
cargo build --locked --release --workspace --all-features
python tests/mcp.py
python creator/tests/bridge.py
```

On a machine with an interactive desktop and a hardware Direct3D 11 adapter, run `cargo test --release --workspace --all-features --locked -- --include-ignored`. For renderer changes, report the resolution, character size and timings from `cargo run --locked --release --example bench -- 1920 1080 6 grid`. This measures CPU grid generation only.

Keep each change focused. Include a test for a bug fix and a screenshot for visual changes. Remove usernames, file paths, credentials and private media from reports. Please submit only work you can distribute under [GPL-3.0-only](LICENSE).

## Packaging

Use a clean checkout. Install Inno Setup 6.7.4 and set `ISCC` to the absolute path of its compiler if needed. Run `python scripts/release.py`. Use `--portable-only` to skip the installer, `--offline` with a populated Cargo cache, or `--out` to select a new output folder. The source ZIP contains tracked files and verified crate archives. GitHub's automatic source snapshots omit the crate archives.

The release workflow builds from a version tag, runs installer checks and prepares an unpublished release for review.
