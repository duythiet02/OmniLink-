---
name: discovery-and-pairing
description: Implement mDNS discovery, manual IP entry, SAS/QR pairing with PAKE, encrypted trust store, rate limiting, and device revocation. Use for milestone M1 pairing work.
---

# Discovery & pairing

Read `docs/02-protocol.md` §2–5 and `docs/03-security.md` §4.

## Discovery

- mDNS service `_omnilink._udp.local` with TXT: `v=1`, `id`, `name`, `os`, `pk` (short
  fingerprint, public), `port`.
- Manual `host[:port]` entry for networks that block mDNS (guest Wi-Fi, VLANs).
- Rate-limit responses; ignore malformed packets; never scan the whole subnet automatically.
- Do not reveal paired-device lists to unauthenticated peers.

## Pairing (two supported flows)

### SAS (SPAKE2)

1. Exchange ephemeral keys over the untrusted channel.
2. Run SPAKE2 to derive a session key.
3. Display a 6-digit SAS (or 4 words) on **both** devices.
4. Both users confirm; only then store the peer fingerprint.
5. Mismatch or timeout → abort, wipe ephemeral keys.

### QR

- Device A shows a QR with `device_id + public_key + one-time token`.
- Token is single-use and expires in ≤120 s.
- Device B scans, confirms, both store the fingerprint.

## Trust store

- Store: `device_id`, fingerprint, display name, OS, granted permissions, timestamps.
- Encrypt at rest using OS facilities (DPAPI / Keychain / Secret Service / Keystore).
- Revoke removes the key material, permissions, and any live session.
- Key rotation requires re-pairing.

## Rate limiting

- After N failed attempts (e.g. 5), lock pairing for a short window (e.g. 60 s), increasing.
- Never permanently lock the owner's own device; provide a local reset.

## Tests (required)

- SAS match → trusted; SAS mismatch → rejected, nothing stored.
- QR token reuse → rejected; expired token → rejected.
- Peer sends a grant during pairing → ignored (no permission granted).
- Revoke → subsequent handshake rejected.

## Anti-patterns

- Silent TOFU without showing a confirmation code.
- Storing keys in plaintext settings files.
- Trusting a device because it is "on the same LAN".
