---
name: testing-and-perf
description: Build the test pyramid (unit, fuzz, integration, e2e), measure latency/throughput/memory against budgets, and run soak tests. Use before any milestone exit or release.
---

# Testing & performance

Read `docs/07-testing.md`.

## Pyramid

- **Unit**: protocol codecs, permission transitions, file path safety, settings normalization.
- **Fuzz**: every network decoder (`cargo-fuzz`); no panics, no OOB.
- **Integration**: loopback peer with real transport on `127.0.0.1`, temp certs.
- **E2E**: two real machines/VMs on a LAN; measure latency and throughput.

## Required security tests

- MITM (wrong cert) rejected.
- Downgrade (old ALPN/version) rejected.
- Peer permission grant rejected.
- IPC from untrusted frame rejected.
- Update with missing/invalid digest rejected; HTTP rejected.
- Path traversal blocked.

## Performance budgets

| Metric | Target |
|---|---|
| Input added latency (wired) | p95 < 15 ms |
| Edge switch | < 100 ms |
| 1080p60 glass-to-glass | p95 < 50 ms |
| Reconnect | < 3 s |
| Memory growth (8h) | < 50 MB |
| Idle CPU | < 1% |

Report p50/p95/p99, not just averages. Regress > 10% without an ADR → block merge.

## Harness tips

- Make clocks injectable; avoid real `sleep` in unit tests.
- Use a fake transport for permission/state-machine tests.
- Use real QUIC only in integration/e2e.
- Capture metrics as CI artifacts for trend tracking.

## Soak & stress

- 8-hour run with input/video/clipboard/file activity.
- Simulate 5–10% packet loss and high jitter; verify recovery.
- Four+ devices; verify resource bounds.

## Done when

- All suites green, budgets met, security tests green, soak passed.
- Results recorded (commit message, CI artifact, or `docs/` note).
