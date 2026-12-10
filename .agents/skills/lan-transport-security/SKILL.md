---
name: lan-transport-security
description: Implement the QUIC/TLS transport with certificate pinning, channel multiplexing, framing, limits, and fail-closed behavior. Use for milestone M1 transport work and any protocol change.
---

# LAN transport & security

Read `docs/02-protocol.md` and `docs/03-security.md` first.

## Design

- QUIC via `quinn`; TLS 1.3 via `rustls`; ALPN `omnilink/1`.
- Each device has a self-signed certificate generated once at install.
- Identity = SHA-256 fingerprint of the public key/cert.
- Peer is accepted only if its fingerprint matches the trust store (or the device is mid-pairing).
- Reject any version/ALPN outside the supported set. No plaintext fallback, ever.

## Framing

```text
ver(1) | type(1) | len(u32 BE) | payload
```

- Max frame size configurable (default 1 MiB for control; video uses datagrams).
- Decoder validates `ver`, `type`, `len` before touching payload; any error closes the connection.
- Every decoder gets a fuzz target.

## Channels

| Channel | Type | Reliable | Notes |
|---|---|---|---|
| control | stream | yes | pairing, permissions, ping |
| input | stream | yes | ordered input events |
| video | datagram (+stream for keyframes) | partial | low latency |
| file | stream | yes | chunked + hash |
| clipboard | stream | yes | size-limited |
| audio | datagram | partial | Opus |

Open a data channel only after the matching permission is **locally** enabled.

## Implementation checklist

- [ ] Certificate generation + secure storage (OS keychain where possible).
- [ ] Fingerprint pinning; clear error on mismatch (no auto-accept).
- [ ] Handshake rejects downgrade and unknown peers.
- [ ] Framing with strict bounds checking.
- [ ] Per-channel backpressure (bounded channels).
- [ ] Idle timeout + reconnect with exponential backoff.
- [ ] Logs contain no keys, tokens, or payload contents.

## Tests (required)

- MITM: present a different cert → connection rejected.
- Downgrade: force old ALPN/version → rejected.
- Malformed frame lengths/types → clean close, no panic.
- Fuzz decoder for 10+ minutes locally before release.

## Anti-patterns

- Disabling certificate verification "for testing".
- Accepting any certificate on first connection without user confirmation.
- Adding a plaintext debug port.
- Logging raw handshake bytes including keys.
