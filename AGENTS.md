# GeoGebraX — Core Development Principles

## 1. Reimplement, Don't Mechanically Translate

Do not mechanically translate GeoGebra's Java source code into Rust.

Study the original source code to understand its architecture, algorithms, mathematical behavior, and feature implementation. Then design and implement idiomatic Rust solutions that preserve the required functionality while taking advantage of Rust's type system, memory safety, concurrency, and performance.

Prioritize clean abstractions, modularity, maintainability, and correctness over matching the original implementation.

## 2. Prioritize the Mathematical Core

The mathematical engine is the foundation of GeoGebraX.

Prioritize implementing and validating the mathematical core before building advanced UI features. This includes expression parsing, evaluation, coordinate systems, geometric objects, dependency tracking, and numerical computation.

The mathematical core must remain independent of GPUI so that it can be tested, optimized, and reused without launching the graphical interface.

Never sacrifice mathematical correctness for visual appearance or development speed.

## 3. GPUI Is the UI Layer, Not the Application Core

Use GPUI as the primary framework for the desktop interface and user interaction.

Keep UI components, application state, mathematical logic, rendering logic, and data management separated through well-defined interfaces.

Do not put mathematical calculations directly inside UI components. Avoid tightly coupling the mathematical engine to GPUI.

The architecture must allow the UI framework or rendering backend to be changed in the future without requiring a rewrite of the mathematical engine.

## 4. Every Milestone Must Be Buildable and Verifiable

Develop GeoGebraX incrementally. Every milestone must leave the project in a working, buildable, and testable state.

Before moving to the next milestone:

- Ensure the project compiles successfully.
- Run relevant unit and integration tests.
- Verify mathematical correctness and important edge cases.
- Check that existing features continue to work.
- Measure performance when the milestone affects computation, memory, or rendering.
- Update technical documentation when architecture or behavior changes.

Do not implement too many features simultaneously. Prefer small, independently verifiable improvements over large, incomplete implementations.

**Definition of done:** A feature is not complete merely because it compiles or looks correct. It must behave correctly, pass relevant tests, integrate cleanly with the architecture, and meet its intended acceptance criteria.
