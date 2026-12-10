---
name: bootstrap-monorepo
description: Initialize the Rust workspace, Tauri app, shared protocol crate, CI, and local check scripts for OmniLink. Use at project start (milestone M0) or when adding a new crate/package.
---

# Bootstrap the OmniLink monorepo

Use this skill for **M0** and whenever the repository skeleton must change.

## Steps

1. Read `docs/01-architecture.md` §2 (layout) and `docs/adr/0001-tech-stack.md`.
2. Create the Rust workspace:

```toml
# Cargo.toml (root)
[workspace]
resolver = "2"
members = [
  "core/crates/omnilink-proto",
  "core/crates/omnilink-transport",
  "core/crates/omnilink-discovery",
  "core/crates/omnilink-pairing",
  "core/crates/omnilink-session",
  "core/crates/omnilink-daemon",
]

[workspace.package]
edition = "2021"
license = "MIT OR Apache-2.0"
rust-version = "1.78"

[workspace.lints.rust]
unsafe_code = "forbid"
```

3. `omnilink-proto` first: version byte, frame header, `Hello`, `PermissionState`.
   - Add `#![forbid(unsafe_code)]`.
   - Add unit tests for encode/decode round-trip and malformed frames.
4. Add `app/` with Tauri v2 (React + TS + Vite), tray icon, a placeholder window.
5. Add `scripts/check.ps1` that runs fmt/clippy/test/lint and exits non-zero on failure.
6. Add `.github/workflows/ci.yml` (matrix: windows, macos, ubuntu) with cache.
7. Do **not** add dependencies without checking licenses (`cargo-deny`).

## Rules

- `unsafe` is forbidden outside `helper/` and FFI crates.
- Every crate starts with a `//!` module doc.
- No feature work in M0; only skeleton + tests + CI.

## Done when

- `cargo test --workspace` passes.
- `cargo clippy --workspace -- -D warnings` passes.
- `cargo fmt --all -- --check` passes.
- CI is green on all three OSes (mobile jobs may be added later).
- App window opens and shows "OmniLink".
