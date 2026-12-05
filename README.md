# GeoGebraX

[![CI](https://github.com/Nguyentudung/geogebrax/actions/workflows/ci.yml/badge.svg)](https://github.com/Nguyentudung/geogebrax/actions/workflows/ci.yml)

A Rust-native mathematical desktop application under incremental development. The UI-independent core includes Cartesian viewport transforms, scalar expressions, a typed construction registry with dependency updates, first-class functions, and 2D graph sampling. The GPUI desktop shell provides a native graphing window with function input, an Algebra View, and pan/zoom.

The Cargo workspace centralizes package version (`0.0.2`), Rust edition (`2024`), and MIT license metadata in the root manifest. New workspace crates should inherit these fields.

Current version: **0.0.2**. Release downloads, when published, are at [GitHub Releases](https://github.com/Nguyentudung/geogebrax/releases). The release workflow targets Linux x86_64 (`.tar.gz` and `.deb`), Windows x86_64 (`.zip`), and macOS Apple Silicon and Intel (`.dmg`). These cross-platform packages have not yet been verified by a GitHub Actions release run; see [release instructions](docs/RELEASING.md).

## Development

```sh
cargo test --workspace
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo run --release -p geogebrax-desktop
cargo run --release -p geogebrax-desktop -- --version
```

The Linux desktop build requires X11 or XWayland (`DISPLAY` set) for a native window manager title bar. Ubuntu GNOME Wayland sessions can run it through XWayland; a Wayland-only session is not currently supported.

The [GeoGebra architecture survey](docs/GEOGEBRA_ARCHITECTURE.md), [feature inventory](docs/FEATURE_INVENTORY.md), [Rust architecture](docs/RUST_ARCHITECTURE.md), [construction model](docs/CONSTRUCTION_MODEL.md), [function engine](docs/FUNCTION_ENGINE.md), [desktop guide](docs/DESKTOP_MVP.md), [GPUI architecture](docs/GPUI_ARCHITECTURE.md), [release instructions](docs/RELEASING.md), and [porting notes](docs/PORTING_NOTES.md) document the source research, implementation scope and licensing boundaries.
