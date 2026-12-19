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

## Translations

Keep the same keys in the three UTF-8 catalogs in `locales/`. Each line uses `key = translation`. Preserve the order and number of `{}` placeholders, leading spaces and file filter suffixes. Run the panel tests separately with `GLIFO_TEST_LANGUAGE` set to `pt-BR`, `en` or `es` to check label widths and inspect screenshots in the target directory.

## SignPath

The [code signing policy](SECURITY.md#code-signing-policy) describes the unsigned release. After Foundation approval, configure the [SignPath GitHub integration](https://docs.signpath.io/trusted-build-systems/github) for this repository. Require a GitHub-hosted build, the approved repository, workflow and tag, and manual approval. Restrict both ZIP artifact configurations to the expected filenames, product name GL1F0 Studio and matching product versions.

| GitHub Actions setting | Value |
| --- | --- |
| `SIGNPATH_API_TOKEN` | Secret for a submitter with no approval rights |
| `SIGNPATH_ORGANIZATION_ID`, `SIGNPATH_PROJECT_SLUG`, `SIGNPATH_POLICY_SLUG` | Repository variables from the approved project |
| `SIGNPATH_BINARIES_CONFIG` | Configuration slug for GL1F0-Studio.exe, glifo-create.exe and glifo-mcp.exe at ZIP root |
| `SIGNPATH_SETUP_CONFIG` | Configuration slug for the versioned setup executable at ZIP root |
| `SIGNPATH_ENABLED` | Set to `true` only after configuring the policy, certificate, timestamping and manual approvers |

Before enabling signing, confirm the approved publisher name in the Windows verification script and add the [required SignPath acknowledgment](https://signpath.org/terms) to the public policy. Never commit a token or certificate. Verify both signed outputs and the final manifest in the draft before publication.
