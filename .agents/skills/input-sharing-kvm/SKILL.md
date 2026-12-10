---
name: input-sharing-kvm
description: Implement cross-platform mouse/keyboard sharing, edge switching, hotkeys, emergency release, and privileged input injection. Use for milestone M3 and any input-routing change.
---

# Input sharing (KVM)

Read `docs/03-security.md` §6 and `docs/06-platform-notes.md`.

## Architecture

```text
capture (local hooks) → normalize(scancode) → router
   local  → OS inject (no-op if already local)
   remote → input channel (ordered, reliable) → peer helper.inject
```

- Capture runs in the daemon (or a small capture process), never in the UI.
- Injection runs only in the privileged helper, never in the UI or daemon webview.
- The router decides local vs remote using the **screen layout** and the active device.

## Normalization

- Use hardware **scancodes**, not layout-dependent characters.
- Define a stable internal key enum; map per OS at the edges.
- Mouse: send relative deltas plus absolute position for edge detection; batch move events.
- Include modifier state explicitly; never rely on OS auto-repeat.

## Edge switching state machine

```text
states: LOCAL | REMOTE(peer)
event: pointer crosses a configured screen edge in direction d
  if LOCAL and edge maps to peer P:
      ask permission engine (input for P)
      if allowed: send "enter P at (edge, offset)"; state = REMOTE(P); suppress local input
  if REMOTE(P) and pointer leaves P's returned region toward local edge:
      send "leave"; state = LOCAL; resume local input
```

- Debounce edge crossing (e.g. 80–120 ms) to avoid oscillation.
- Keep a visible indicator when control is remote.
- Support a configurable "home" hotkey to return control immediately.

## Hotkeys & emergency release

- Global emergency hotkey (default `Ctrl+Alt+Shift+Esc`, configurable) handled by daemon/helper,
  not the UI, so it works when the UI is stalled.
- On emergency: stop all remote input, mark session untrusted, show a notification, require a local
  action to resume.
- Optional per-peer "lock" hotkey to pin control to one device.

## Injection per OS

| OS | Mechanism | Caveats |
|---|---|---|
| Windows | `SendInput`; Interception driver for games | UIPI blocks low→high integrity |
| macOS | `CGEvent` / `IOHIDPostEvent` | Needs Accessibility + Input Monitoring |
| Linux | `uinput` + `evdev` | Wayland compositors may block global injection |
| Android | `AccessibilityService` (limited) | Not equivalent to desktop injection |

Injection must:
- Verify the session is `READY` and permission `input` is enabled **now**.
- Reject commands from any source other than the authenticated daemon IPC.
- Never log key sequences.

## Latency budget

- Capture → send: < 3 ms.
- Network (LAN wired): < 10 ms typical.
- Inject: < 2 ms.
- Target p95 end-to-end < 15 ms. Measure and report.

## Tests (required)

- No lost key-up events under load.
- Edge crossing enters/leaves exactly once (no oscillation).
- Emergency hotkey stops input within 50 ms.
- Peer cannot inject when permission is off or session is not READY.
- Layout independence: same scancodes across en-US/vi-VN.

## Anti-patterns

- Injecting input from the webview/UI process.
- Sending characters instead of scancodes.
- Auto-granting input on connect.
- Blocking the async runtime with synchronous input hooks.
