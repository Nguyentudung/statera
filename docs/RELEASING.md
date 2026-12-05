# Building and releasing GeoGebraX

The Cargo workspace is the development version source of truth. Both packages inherit `workspace.package.version` from the root `Cargo.toml`; the current version is `0.0.2`. For a release, the pushed `vMAJOR.MINOR.PATCH` tag supplies the release version. The workflow checks it against the root workspace version and every package version before building. It never edits the version.

The desktop executable embeds `env!("CARGO_PKG_VERSION")` and prints `GeoGebraX MAJOR.MINOR.PATCH` with `--version`. Linux archive and Debian package filenames, Debian `Version`, Windows executable `FileVersion` and `ProductVersion`, and macOS `CFBundleShortVersionString` and `CFBundleVersion` all use the version extracted from the validated tag. Windows `ProductName` and macOS `CFBundleName` are `GeoGebraX`. Each packaging script checks the built executable and the packaged output against that version; a mismatch fails the build before artifact upload. The publish job checks the exact set of versioned filenames, generates `SHA256SUMS` from those packages, and creates a Release titled `GeoGebraX v{VERSION}`.

## Source repository and Release Assets

CI on ordinary pushes and pull requests runs formatting, compilation, tests, Clippy, and a desktop release build. It never publishes. A tag push triggers the separate release workflow. Its four GitHub-hosted runners build into their own temporary `target/` and `dist/` directories. Cargo registry and Git dependency downloads are cached; compiled `target/` directories are not cached. `actions/upload-artifact` transfers the five packages to the publishing job with a one-day retention period. That job attaches the packages and `SHA256SUMS` directly to the GitHub Release. No workflow commits, pushes, or uploads packages to a source branch. GitHub supplies source ZIP and TAR archives automatically; the workflow does not generate duplicate source archives.

For a tag such as `v0.0.2`, the Release Assets are `geogebrax-0.0.2-linux-x86_64.tar.gz`, `geogebrax-0.0.2-linux-x86_64.deb`, `geogebrax-0.0.2-windows-x86_64.zip`, `geogebrax-0.0.2-macos-arm64.dmg`, `geogebrax-0.0.2-macos-x86_64.dmg`, and `SHA256SUMS`. The macOS Apple Silicon archive uses the user-facing `arm64` name while its Rust target is `aarch64-apple-darwin`. Build output is ignored by Git; a local `dist/` directory is never required to publish.

## Supported build targets

| Package | Runner | Rust target | Output |
| --- | --- | --- | --- |
| Linux x86_64 | `ubuntu-24.04` | `x86_64-unknown-linux-gnu` | `.tar.gz`, `.deb` |
| Windows x86_64 | `windows-2022` | `x86_64-pc-windows-msvc` | `.zip` |
| macOS Apple Silicon | `macos-15` | `aarch64-apple-darwin` | `.dmg` containing `.app` |
| macOS Intel | `macos-15-intel` | `x86_64-apple-darwin` | `.dmg` containing `.app` |

The Linux package uses GPUI's X11 backend so Ubuntu GNOME supplies native window decorations through X11 or XWayland. The Windows and macOS packages select GPUI's native platform code through target-specific Cargo dependencies. `macos-15` and `macos-15-intel` are GitHub-hosted runner labels; check their current availability before changing the matrix. Local Linux builds do not prove Windows or macOS compilation; those builds remain subject to their first GitHub Actions runs.

## Linux runtime

The Linux binary is dynamically linked. On the development machine, `ldd target/x86_64-unknown-linux-gnu/release/geogebrax-desktop` showed `libxcb.so.1`, `libxkbcommon.so.0`, `libxkbcommon-x11.so.0`, `libxcb-xkb.so.1`, `libgcc_s.so.1`, `libm.so.6`, and `libc.so.6` (plus XCB's `libXau` and `libXdmcp` dependencies). GPUI's GPU renderer also needs a Vulkan-capable system driver. The Debian package declares XCB/XKB, Vulkan, and fontconfig runtime dependencies. A portable archive relies on the host to provide them. On Ubuntu:

```sh
sudo apt install libxcb1 libxcb-xkb1 libxkbcommon0 libxkbcommon-x11-0 libvulkan1 libfontconfig1
```

The portable archive includes an executable, desktop entry, license, and README. The `.deb` installs the executable and desktop entry. There is no distributable application icon yet; the desktop entry uses the system `applications-education` icon. No external runtime asset is loaded by the desktop crate.

## Windows and macOS packaging

The Windows archive includes the `.exe`, license, and launch README. A Windows resource generated at build time supplies executable properties, including product and file versions. It does not bundle Windows system DLLs. The workflow verifies executable version properties on its Windows runner; runtime DLL inspection and an interactive launch still require follow-up before claiming the ZIP is operational on a user machine.

The macOS DMGs contain a correctly structured `GeoGebraX.app` with `Contents/MacOS/geogebrax-desktop`, `Contents/Info.plist`, and resources. These builds are **unsigned and not notarized**. Gatekeeper may require explicit user approval. Signing and notarization require an Apple Developer account, certificate, and notarization credentials; none are configured or used by this workflow. No app icon is bundled yet.

## Release procedure

Update `workspace.package.version` in the root manifest, then update the lockfile and check metadata. The two packages inherit the new version; do not edit package manifests separately. The tag must use that exact version, for example `v0.0.2` for workspace version `0.0.2`. Do not change the source version during the release workflow.

```sh
# The manifest currently says 0.0.2; update these example commands for later versions.
cargo metadata --no-deps --format-version 1
cargo check --workspace
cargo test --workspace
cargo run --release -p geogebrax-desktop -- --version
git status --short
git ls-files | grep -E '(^|/)(dist|target)/|\.(deb|dmg|zip|tar\.gz|exe)$' && echo 'Remove tracked build output before tagging' || true
git add -A
git diff --cached --check
git diff --cached --name-only
git commit -m "Release version 0.0.2"
git tag v0.0.2
git push origin main
git push origin v0.0.2
```

Review `git status` and the staged diff before committing; verify that no package or build output is staged. The first release commit must include the workflow and packaging scripts as well as the code. Never tag a commit whose Cargo version differs from the tag. Pushing the tag triggers `.github/workflows/release.yml`. Its `version` job checks the tag against the root manifest and all package versions. Each build checks the packaged version metadata; all four build jobs must succeed and upload their packages before the `publish` job can run. The publishing job checks every expected filename, creates and verifies `SHA256SUMS`, then creates a draft GitHub Release. It checks the uploaded asset names before publishing. If upload or verification fails, the release stays unpublished as a draft and requires inspection before retrying. A failed required platform build prevents release creation entirely.

Monitor and download with GitHub CLI or the verified repository page:

```sh
gh run list --workflow release.yml --repo Nguyentudung/geogebrax
gh run watch --repo Nguyentudung/geogebrax
gh release view v0.0.2 --repo Nguyentudung/geogebrax
gh release download v0.0.2 --repo Nguyentudung/geogebrax --dir geogebrax-0.0.2
cd geogebrax-0.0.2 && sha256sum --check SHA256SUMS
```

Release page: <https://github.com/Nguyentudung/geogebrax/releases>. Workflow artifacts are temporary intermediate outputs; users should download from the GitHub Release. The first cross-platform release must be reviewed after CI runs, including Windows DLL behavior and macOS app launch. Do not assume successful compilation alone proves runtime behavior.
