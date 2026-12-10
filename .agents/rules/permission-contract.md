---
trigger: model_decision
description: "Applies when implementing or reviewing permissions, consent UX, pairing trust, revocation, or any feature that grants a peer access to input, screen, clipboard, files, audio, camera, mic, or notifications."
---

# Permission contract

## Features

`input`, `screen_view`, `screen_control`, `clipboard_out`, `clipboard_in`, `file_send`,
`file_receive`, `audio_out`, `audio_in`, `camera`, `mic`, `notifications`.

Each permission is **per peer** and **per direction**.

## Transitions

| From → To | Allowed actor | Effect |
|---|---|---|
| off → on | local UI only | may require explicit confirmation |
| on → off | local UI or peer revoke | always accepted |
| request | peer | show prompt; do **not** enable |
| persist | — | store per peer; dangerous ones default off on reconnect |

## Hard rules

- The permission engine is the **only** gate. No feature reads settings directly to bypass it.
- Any peer message setting a permission `true` is discarded (or downgraded to a request) and logged as a warning.
- On session loss: `input`, `screen_control`, `camera`, `mic` → off (default policy).
- Revoking a device wipes its keys, permissions, and sessions.
- High-risk permissions require a visible "active" indicator and a one-click stop.

## Required tests (table-driven)

- Fresh peer → all permissions off.
- Peer grant → rejected + warning.
- Peer revoke → accepted.
- Reconnect → dangerous permissions off by default.
- Device revoke → keys, permissions, and sessions gone.
