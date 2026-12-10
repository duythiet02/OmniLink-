---
trigger: always_on
description: "Non-negotiable security invariants for OmniLink. Applies to every change, every file, every PR."
---

# Security invariants (non-negotiable)

1. **Mutual authentication** completes before any data channel opens.
2. **Everything is encrypted** (QUIC + TLS 1.3). No plaintext mode, and no "disable TLS for debugging" in a release build.
3. **Identity is pinned** by SHA-256 fingerprint. A changed key requires re-pairing; never auto-accept.
4. **The receiver decides permissions.** Only the local UI may grant (`false → true`). A peer may revoke (`true → false`) or request. A peer message that tries to grant is discarded.
5. **A fresh peer has every sharing permission off.**
6. **Emergency stop** works even if the UI is stalled (handled in the daemon/helper via a global hotkey).
7. **Updates** require HTTPS + declared size + SHA-256 + a valid signature. No size-only fallback. A fork must not auto-install upstream binaries over itself.
8. **Never change the host firewall profile** (Public → Private) or remove an explicit inbound block rule automatically.
9. **Local IPC is sender-checked.** Handlers verify the registered local main frame; block navigation, redirects, webviews, and unexpected popups.
10. **Fail closed** on any authentication, permission, or integrity error.

If a request conflicts with an invariant: **stop and report**. Do not weaken it, not even temporarily.
