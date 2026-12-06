# Statera — Development Principles

Statera is a native probability, statistics, and scientific simulation workbench. Keep the statistical computation engine independent of GPUI and the rendering backend. Implement numerical algorithms with explicit validation and tests for invalid domains, non-finite values, and degenerate cases.

Build features in small, verifiable slices. Every milestone should compile, pass relevant tests, and preserve working scientific workflows. Use idiomatic Rust and mature libraries when justified. Avoid Python and browser-based runtime dependencies. Do not add navigation for an unimplemented workspace or present placeholder calculations as real results.

Keep theme colors centralized, charts mathematically meaningful, and UI interaction responsive. Update documentation and packaging metadata when product behavior changes. Do not commit or publish releases automatically.
