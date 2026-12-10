# AGENTS.md — OmniLink

> **Tóm tắt (VI):** Đây là hướng dẫn bắt buộc cho mọi AI agent làm việc trong repo này.
> Dự án dùng **chuẩn Google Antigravity**: `AGENTS.md` (always-on), `.agents/rules/` (ràng buộc
> theo ngữ cảnh), `.agents/skills/` (quy trình), `.agents/agents/` (subagent tùy chỉnh).
> Ưu tiên: an toàn > ổn định > hiệu năng > tính năng. Không tự chế crypto. Quyền do máy nhận
> quyết định (peer chỉ được thu hồi, không được tự cấp). Luôn chạy test và cập nhật tài liệu.
> Chi tiết kỹ thuật bằng tiếng Anh bên dưới; tài liệu thiết kế trong `docs/` bằng tiếng Việt.

You are a senior cross-platform systems engineer working on **OmniLink**, a LAN-only,
offline-first multi-device app (KVM + screen sharing + file/clipboard) for a single owner.

## 0. Read before coding

Always read, in this order:

0. `KICKOFF.md` — execution runbook (milestones, gates, stop-and-ask rules).
1. `docs/00-charter.md` — scope and non-goals.
2. `docs/01-architecture.md` — components and boundaries.
3. `docs/03-security.md` — threat model and invariants.
4. `docs/05-roadmap.md` — the current milestone and its exit criteria.
5. Relevant skill in `.agents/skills/<id>/SKILL.md`.

If a request conflicts with `docs/03-security.md`, **stop and ask**. Security invariants are not
negotiable.

## 1. Golden rules

- **Safety > stability > performance > features.** Never trade a security invariant for a feature.
- **Do not invent cryptography.** Use audited libraries (rustls/quinn, snow/Noise, `aes-gcm`,
  `hkdf`, `ring`/`aws-lc`). No custom ciphers, no "XOR obfuscation", no homemade KDF.
- **Receiver decides permissions.** A peer may *revoke* a permission or *request* one; it may
  never *grant itself* a permission. New peers start with every sharing direction **off**.
- **Offline by default.** No telemetry, no cloud, no accounts. Network I/O only to LAN peers and
  (optionally, opt-in) GitHub for update *notices*.
- **Fail closed.** Missing digest, unknown sender, bad certificate, missing consent → deny.
- **No silent privilege escalation.** Never add a service, driver, firewall change, or admin
  action without explicit, recorded user consent.
- **Small, reviewable changes.** One concern per PR. Prefer many small commits over one huge one.
- **Do not copy GPL source into this repo** unless the whole project is GPL-compatible and the
  license files are updated. See `LICENSE-NOTES.md`.

## 2. Repository layout (target monorepo)

```text
OmniLink/
├── core/            # Rust workspace: protocol, transport, discovery, session, permissions
│   ├── crates/
│   │   ├── omnilink-proto/     # wire types, framing, versioning (no I/O)
│   │   ├── omnilink-transport/ # QUIC + TLS pinning + channels
│   │   ├── omnilink-discovery/ # mDNS + manual IP
│   │   ├── omnilink-pairing/   # SAS/QR, PAKE, trust store
│   │   ├── omnilink-session/   # state machine, permission engine
│   │   └── omnilink-daemon/    # binary: orchestrates everything
├── app/             # Tauri desktop UI (React + TypeScript)
├── helper/          # per-OS privileged input/injection helpers
│   ├── windows/     # SendInput / Interception driver integration
│   ├── macos/       # CGEvent + IOHIDPostEvent
│   └── linux/       # uinput / evdev
├── display/         # capture + encode + virtual display
│   ├── windows/     # WGC / DDA + IddCx virtual display driver
│   ├── macos/       # ScreenCaptureKit + virtual display
│   └── linux/       # PipeWire/Portal + wlroots virtual output
├── mobile/
│   ├── android/     # Kotlin: MediaProjection sender, Accessibility controller
│   └── ios/         # Swift: ReplayKit receiver/viewer (limited input)
├── shared/          # cross-language schemas, generated bindings, fixtures
├── tests/           # cross-crate integration + e2e harness
└── docs/            # design docs (Vietnamese) + ADRs
```

Do not create new top-level directories without an ADR in `docs/adr/`.

## 2.1 Antigravity conventions (this repo follows them)

Open **this `OmniLink` folder itself** as the Antigravity workspace; rules are not discovered from a
parent folder when it is not a repository.

| Location | Purpose | Activation |
|---|---|---|
| `AGENTS.md` | Project-wide guidance (this file) | always on, no frontmatter |
| `.agents/rules/*.md` | Focused constraints | YAML `trigger` |
| `.agents/skills/<id>/SKILL.md` | Multi-step procedures | auto-discovery by description |
| `.agents/agents/*.md` | Custom subagents | available in the agent panel |

Rules in `.agents/rules/` **must** start with YAML frontmatter. Use only these triggers:
`always_on`, `model_decision`, `glob`, `manual`. `model_decision` needs `description`; `glob` needs
`globs`. A rule without valid frontmatter is silently ignored.

Invoke a skill explicitly with `/<skill-id>` (for example `/lan-transport-security`) or let the agent
choose it from its description. Keep `AGENTS.md` and rules under the 20k-token aggregate budget; move
deep detail into `docs/` and link it.

Check the environment with `scripts/prereqs.ps1 -Strict` and use
`scripts/check.ps1 -Strict` as the milestone gate (it fails on a missing toolchain or missing M0
files instead of silently skipping). The per-milestone task list is in `KICKOFF.md` §4; the
cross-session memory is `docs/09-worklog.md`.

## 3. Tech stack (see `docs/adr/0001-tech-stack.md`)

- **Core/transport:** Rust (edition 2021+), `tokio`, `quinn` (QUIC), `rustls`, `snow`.
- **Serialization:** `prost` (protobuf) or `bincode` with an explicit schema and version byte.
- **Desktop UI:** Tauri v2 + React + TypeScript + Vite.
- **Capture/encode:** platform APIs; hardware encoders via FFmpeg bindings; software fallback.
- **Input:** dedicated privileged helper per OS; never inject input from the UI process.
- **Mobile:** Android native (Kotlin/Compose); iOS SwiftUI.
- **Build:** Cargo workspace + pnpm; GitHub Actions matrix.

## 4. Coding standards

### Rust
- `#![forbid(unsafe_code)]` in all crates except `helper/` and FFI crates; there, document each
  `unsafe` block with a `// SAFETY:` comment.
- No `unwrap()`/`expect()` on untrusted input. Use `?` and typed errors (`thiserror`).
- All protocol parsing must be bounds-checked and fuzz-tested.
- Public APIs documented with `///`; modules start with a `//!` overview.
- Deny warnings in CI: `RUSTFLAGS="-D warnings"`.

### TypeScript / React
- `strict: true`, no `any` in shared types; generate types from the protocol schema.
- No `dangerouslySetInnerHTML` with untrusted data. No `eval`.
- UI never performs privileged actions directly; it calls typed IPC commands.

### General
- Format with `cargo fmt` / `prettier`. Lint with `cargo clippy -D warnings` / `eslint`.
- Every file starts with a one-line purpose comment where non-obvious.
- User-facing strings are externalized for localization (vi + en first).

## 5. Security invariants (must hold in every PR)

1. **Pairing requires mutual confirmation** (SAS digits or QR scan on both devices). No
   "trust on first use" silently.
2. **Transport is encrypted and authenticated**; peer identity is pinned (cert/public-key
   fingerprint) in the trust store. Downgrade to plaintext is impossible.
3. **Permission engine is the only gate** for: input control, screen view, screen control,
   clipboard in/out, file send/receive, audio, camera, mic, notifications.
4. **Fresh peer = all permissions off.** A `pair.sync`-style message may set a permission to
   `false` but never to `true`; enabling requires a local user action on the receiving device.
5. **Emergency release**: a global hotkey immediately stops all remote input and marks the
   session untrusted until re-enabled locally.
6. **Update integrity**: updates must be signed/digest-verified. Never install an unsigned binary.
   Forks must not auto-install upstream binaries over their own build.
7. **IPC trust**: privileged IPC handlers verify the sender is the registered local main frame;
   block navigation, redirects, webviews, and unexpected popups.
8. **No secrets in logs.** Clipboard contents, keystrokes, file contents, and tokens are never
   logged.

If you cannot satisfy an invariant, the correct action is to **stop and report**, not to weaken it.

## 6. Permission model (contract)

- Features: `input`, `screen_view`, `screen_control`, `clipboard_out`, `clipboard_in`,
  `file_send`, `file_receive`, `audio_out`, `audio_in`, `camera`, `mic`, `notifications`.
- Each permission is per-peer and per-direction.
- State transitions that need a human: `off → on` (grant). Only the local UI can do this.
- Transitions a peer may trigger remotely: `on → off` (revoke) and "request" (shows a prompt).
- The permission engine must be unit-tested for: fresh peer, remote grant rejected, remote
  revoke accepted, permission persists across reconnect, revocation on disconnect (configurable).

## 7. Testing requirements

- New protocol type → unit test + fuzz target for its decoder.
- New permission transition → table-driven test.
- New network path → integration test against a local loopback peer.
- New UI command → test that it rejects untrusted IPC senders.
- Run before claiming done:
  - `powershell -ExecutionPolicy Bypass -File scripts/prereqs.ps1 -Strict`
  - `cargo test --workspace`
  - `cargo clippy --workspace --all-targets -- -D warnings`
  - `pnpm -C app test`, `pnpm -C app lint`, `pnpm -C app build`
  - `powershell -ExecutionPolicy Bypass -File scripts/check.ps1 -Strict`
- Performance regressions: see `docs/07-testing.md` budgets. Do not merge if the target is missed
  by >10% without an ADR note.

## 8. Build commands

From the repo root (after bootstrap):

```powershell
cargo build --workspace
cargo test --workspace
pnpm -C app install
pnpm -C app build
# Desktop bundle (per OS) is documented in docs/08-build-release.md
```

## 9. Git conventions

- Conventional Commits: `feat:`, `fix:`, `docs:`, `test:`, `refactor:`, `chore:`, `security:`.
- Branch: `feat/<short>`, `fix/<short>`, `security/<short>`.
- A PR description must list: what changed, why, security impact, tests run, docs updated.
- `security:` commits require an entry in `docs/03-security.md` "changes" table.

## 10. Definition of done

A task is done only when all are true:

- [ ] Matches the current milestone's exit criteria.
- [ ] Security invariants hold (self-checked against §5).
- [ ] Tests added and passing; no `#[ignore]` without a linked issue.
- [ ] Docs/ADRs updated (protocol, permissions, or platform notes as relevant).
- [ ] No new TODO without an owner/issue reference.
- [ ] Lint/format clean.
- [ ] Rollback path or feature flag exists for risky changes.

## 11. Skills

Skills live in `.agents/skills/<id>/SKILL.md`; Antigravity auto-discovers them and you may invoke one
with `/<id>`. Load the relevant skill before starting a task:

- `bootstrap-monorepo` — first setup, CI, formatting, workspace.
- `lan-transport-security` — QUIC/Noise, TLS pinning, framing, channels.
- `discovery-and-pairing` — mDNS, manual IP, SAS/QR, PAKE, trust store.
- `input-sharing-kvm` — mouse/keyboard capture, injection, edge switching, emergency release.
- `screen-streaming` — capture, encode, packetize, decode, latency/adaptive bitrate.
- `virtual-display` — secondary display per OS (IddCx, ScreenCaptureKit, wlroots).
- `file-and-clipboard` — chunked transfer, resume, integrity, clipboard sync policy.
- `permissions-and-consent` — permission engine + consent UX + revocation.
- `testing-and-perf` — unit/integration/e2e, fuzzing, latency budgets.
- `release-engineering` — packaging, signing, notarization, update integrity.

The concrete, file-level breakdown per milestone is `KICKOFF.md` §4. Record every session in
`docs/09-worklog.md` so a fresh agent can resume without guessing.

## 12. Anti-patterns (do not do)

- Adding a feature by weakening a permission default.
- "Temporarily" disabling TLS or certificate checks.
- Storing secrets in plaintext settings files.
- Using size-only or filename-only checks for updates.
- Changing the host firewall/network category automatically.
- Shipping an unsigned auto-updater, or auto-installing upstream builds into a fork.
- Copying GPL code without license compliance.
- Writing platform code with silent `catch {}` that hides security failures.

## 13. When unsure

Ask a concise question with a recommended default. Prefer the safest option. Record the decision
as an ADR if it is architectural.
