---
trigger: model_decision
description: "Applies when adding dependencies, copying external code, or preparing a release artifact."
---

# License & supply chain

- The project is **clean-room**: do not copy GPL/AGPL source into the repo. See `LICENSE-NOTES.md`.
- Prefer MIT/Apache-2.0/BSD dependencies. Avoid strong copyleft if the project stays private.
- Run `cargo-deny` for Rust and `license-checker` for JS before release.
- Record new third-party licenses in `docs/08-build-release.md`.
- Pin versions and commit lockfiles. Review new transitive dependencies.
- Never commit signing keys, tokens, or secrets. Use protected CI environments.
- Release artifacts must be signed (Authenticode / Developer ID + notarization / package signatures).
- Update manifests require HTTPS + size + SHA-256 + signature. No exceptions.
