# GeoGebraX

A Rust-native mathematical desktop application under incremental development. The UI-independent core currently includes Cartesian viewport transforms, scalar expressions, a typed construction registry with dependency updates, first-class functions, and 2D graph sampling. The usable GPUI application is planned in [the roadmap](docs/FEATURE_ROADMAP.md).

The Cargo workspace centralizes package version (`0.0.1`), Rust edition (`2024`), and MIT license metadata in the root manifest. New workspace crates should inherit these fields.

## Development

```sh
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
```

The [GeoGebra architecture survey](docs/GEOGEBRA_ARCHITECTURE.md), [feature inventory](docs/FEATURE_INVENTORY.md), [Rust architecture](docs/RUST_ARCHITECTURE.md), [construction model](docs/CONSTRUCTION_MODEL.md), [function engine](docs/FUNCTION_ENGINE.md), and [porting notes](docs/PORTING_NOTES.md) document the source research, implementation scope and licensing boundaries.
