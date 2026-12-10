---
name: release-engineering
description: Package, code-sign, notarize, and publish OmniLink with a signed update manifest, protected CI secrets, rollback plan, and license compliance. Use for milestone M6 and every release.
---

# Release engineering

Read `docs/08-build-release.md` and `docs/03-security.md` §9.

## Pre-release gate

- [ ] CI green on all target OSes.
- [ ] E2E performance budgets met.
- [ ] Security tests green; no open security TODOs.
- [ ] Protocol version compatibility documented.
- [ ] Changelog written (what changed, user actions needed, protocol changes).

## Signing

| OS | Tool | Notes |
|---|---|---|
| Windows | Authenticode (EV) | timestamp; sign exe/msi/msix; driver needs attestation |
| macOS | Developer ID + notarytool | hardened runtime, minimal entitlements, staple |
| Linux | gpg / distro signing | publish SHA-256 checksums |
| Android | keystore | protect keystore; sign APK/AAB |
| iOS | Apple Developer | provisioning + App Store/TestFlight |

Never commit signing keys. Use protected CI environments and short-lived credentials.

## Update manifest

```json
{
  "version": "1.2.3",
  "platform": "windows-x86_64",
  "url": "https://.../OmniLink-1.2.3.exe",
  "size": 12345678,
  "sha256": "…",
  "signature": "base64(ed25519(...))",
  "notes_url": "https://.../notes/1.2.3"
}
```

Client rules:
- HTTPS only; reject redirects to insecure URLs.
- Verify size, SHA-256, and signature before install.
- No size-only fallback.
- A fork must **not** auto-install upstream binaries over itself.

## Rollback

- Keep the previous signed build available.
- Document downgrade steps and data compatibility.
- If a release is bad, yank the manifest entry and publish a fixed version.

## License compliance

- `cargo-deny` for Rust; `license-checker` for JS.
- Include third-party license list in the artifact.
- Respect `LICENSE-NOTES.md` (GPL reuse rules).

## Done when

- Signed artifacts exist for each platform.
- Manifest verifies end-to-end on a clean machine.
- Release notes published.
- Rollback verified.
