---
trigger: glob
globs: "**/*.rs"
description: "Rust safety, error-handling, and style standards for OmniLink crates."
---

# Rust standards

- `#![forbid(unsafe_code)]` in every crate except `helper/` and explicit FFI crates.
- In FFI/`unsafe` code, every block needs a `// SAFETY:` comment explaining the invariant.
- Never `unwrap()`/`expect()` on untrusted input. Return typed errors (`thiserror`).
- All protocol parsers must be bounds-checked and have a fuzz target.
- No blocking I/O on the async runtime; use `spawn_blocking` when necessary.
- Use bounded channels; backpressure is required on every data path.
- Public items documented with `///`; modules start with a `//!` overview.
- CI denies warnings: `cargo clippy --workspace --all-targets -- -D warnings`.
- Format with `cargo fmt`. Do not hand-format.
- No `unsafe` shortcut for performance without an ADR and a benchmark.
