# Building and releasing Statera

The workspace version in `Cargo.toml` is the development version. A release tag `vMAJOR.MINOR.PATCH` must match it exactly; `.github/workflows/release.yml` rejects any mismatch across Cargo packages. The tag supplies the version used in package filenames and release title. The executable reports `Statera VERSION` through `--version` using `env!("CARGO_PKG_VERSION")`.

## Local checks

```sh
cargo fmt --all -- --check
cargo check --workspace
cargo test --workspace
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo build --release -p statera-desktop
./target/release/statera-desktop --version
```

On Ubuntu, install GPUI build prerequisites including `pkg-config`, `cmake`, `clang`, `libclang-dev`, X11/XCB, XKB, fontconfig, freetype and Vulkan headers. The Linux executable uses X11/XWayland and dynamically linked runtime libraries, including XCB/XKB and a Vulkan-capable driver.

## Version and tag

Update `[workspace.package].version` in the root manifest, run `cargo check --workspace` to refresh `Cargo.lock`, run the checks above, and commit the source/version update yourself. After confirming the configured Git remote is the intended Statera release repository:

```sh
git add Cargo.toml Cargo.lock
# Add other intended source files, then commit with your own message.
git commit -m 'release: prepare v0.0.2'
git tag v0.0.2
git push origin HEAD
git push origin v0.0.2
```

Replace `0.0.2` with the version actually in Cargo.toml. Pushing ordinary source triggers CI only. Pushing the matching tag triggers Linux x86_64, Windows x86_64, macOS Apple Silicon and macOS Intel builds. Publication waits for all required jobs. No source repository artifact directory is committed; `dist/` exists only on Actions runners and is ignored locally.

Expected release assets for version `0.0.2` are:

- `statera-0.0.2-linux-x86_64.tar.gz`
- `statera-0.0.2-linux-x86_64.deb`
- `statera-0.0.2-windows-x86_64.zip`
- `statera-0.0.2-macos-arm64.dmg`
- `statera-0.0.2-macos-x86_64.dmg`
- `SHA256SUMS`

Each package script checks executable and package metadata against the tag version. Windows executable properties contain Statera product and file versions. macOS bundles contain `CFBundleName=Statera`, `CFBundleShortVersionString`, and `CFBundleVersion`. Linux Debian metadata contains the matching `Version`. The publishing job checks all filenames and checksums before creating a GitHub Release titled `Statera vVERSION`.

The macOS builds are unsigned and not notarized. Windows and macOS runtime behavior and package validity require actual CI artifacts and platform launches; source inspection and a Linux build do not prove them. Do not publish a tag until those checks have been reviewed.
