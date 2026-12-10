---
trigger: model_decision
description: "Applies when changing wire formats, framing, discovery messages, channels, ALPN, or version negotiation in OmniLink."
---

# Protocol & compatibility

- Every frame: `ver(1) | type(1) | len(u32 BE) | payload`. Validate `ver`, `type`, `len` before reading.
- Max frame size is configurable with a safe default (1 MiB for control). Reject over-size frames.
- Every decoder has a fuzz target; no panic, no out-of-bounds read.
- Bump the protocol `version` for incompatible changes. Reject unsupported versions; never negotiate down to plaintext.
- Within a major version, only add protobuf fields; never reuse or change the meaning of a field number.
- Keyframes go on a reliable stream; dependent video frames on datagrams. Do not make input depend on datagrams.
- Discovery messages must be size-limited and rate-limited. Do not leak paired-device lists to unauthenticated peers.
- No protocol shortcut that skips authentication or permission checks, even behind a flag.
- Document the change in `docs/02-protocol.md` and add an ADR if it changes architecture.
