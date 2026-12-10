---
name: permissions-and-consent
description: Implement the central permission engine and consent UX: local-only grants, peer revoke/request, fresh-peer defaults, persistence policy, and emergency release. Use whenever a feature adds a permission or changes access.
---

# Permissions & consent

Read `docs/03-security.md` §5. This is the most security-critical module.

## Model

- Features: `input`, `screen_view`, `screen_control`, `clipboard_out`, `clipboard_in`,
  `file_send`, `file_receive`, `audio_out`, `audio_in`, `camera`, `mic`, `notifications`.
- Each permission is per **peer** and per **direction**.
- A **fresh peer** starts with every permission `false`.

## Transition table

| From → To | Allowed actor | Effect |
|---|---|---|
| off → on | **local UI only** | may require explicit confirmation |
| on → off | local UI or peer revoke | always accepted |
| request | peer | show prompt; do **not** enable |
| persist | — | store per peer; dangerous ones default off on reconnect |

## Engine rules

- Single source of truth; every feature asks the engine before acting.
- Any message from a peer that tries to set a permission `true` is discarded (or downgraded to a
  request) and logged as a warning.
- On session loss: `input`, `screen_control`, `camera`, `mic` → off (default policy).
- Revoking a device wipes its permissions, keys, and sessions.

## Consent UX

- Show a clear prompt: who, what, direction, and risk.
- High-risk (`screen_control`, `input`, `camera`, `mic`) gets an explicit confirmation and a visible
  indicator while active.
- Provide a one-click **privacy pause** and **emergency stop**.
- Never pre-check a dangerous permission by default.

## Tests (required, table-driven)

- Fresh peer → all off.
- Peer grant → rejected + warning.
- Peer revoke → accepted.
- Reconnect → dangerous permissions off by default.
- Device revoke → all permissions + session gone.
- Every feature path consults the engine (no bypass).

## Anti-patterns

- Letting `pair.sync`-style messages enable a permission.
- Persisting `input` as enabled across sessions by default.
- Hiding the "remote control active" indicator.
- A feature reading settings directly instead of the engine.
