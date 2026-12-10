---
name: screen-streaming
description: Implement screen capture, GPU encoding, packetization with FEC, adaptive bitrate, decoding, and presentation for remote view/control. Use for milestone M4 and any video pipeline change.
---

# Screen streaming (remote view & control)

Read `docs/01-architecture.md` §4.2 and `docs/06-platform-notes.md`.

## Pipeline

```text
capture → color convert → encode (HW) → packetize + FEC
        → QUIC datagram (keyframe via stream)
peer: reassemble → decode (HW) → present
```

## Capture

- Windows: WGC (preferred) with DDA fallback; handle HDR/10-bit conversion.
- macOS: ScreenCaptureKit; requires Screen Recording permission.
- Linux: PipeWire + xdg-desktop-portal (Wayland), XShm (X11).
- Capture only while `screen_view`/`screen_control` is enabled and a viewer exists.

## Encoding

- Prefer hardware: NVENC, AMF, QSV, VideoToolbox, VAAPI.
- Software fallback: x264/x265/SVT-AV1 with low-latency presets.
- Codec negotiation at session start; allow H.264 baseline for compatibility.
- Keyframe interval adaptive (e.g. 1–2 s) and on-demand (PLI) for new viewers/loss.

## Packetization & FEC

- Frame → MTU-sized packets with frame id + packet index.
- Keyframes sent on a reliable QUIC stream; dependent frames as datagrams.
- FEC: XOR/Reed–Solomon for small loss; retransmit only keyframes if needed.
- Dropped dependent frame → request keyframe or wait for next.

## Adaptive bitrate

Inputs: RTT, loss %, send queue, decode time.
- Lower bitrate/resolution/fps when congested; prioritize latency over quality.
- Configurable presets: Low-latency / Balanced / Quality.
- Never let the send queue grow unbounded.

## Presentation

- Jitter buffer small (e.g. 1–2 frames) for interactive mode.
- Render on GPU where possible; avoid CPU copies.
- Handle monitor selection and DPI/scaling correctly.

## Budgets

| Metric | Target |
|---|---|
| 1080p60 glass-to-glass | p95 < 50 ms (wired LAN) |
| 4K60 interactive | < 80 ms |
| Loss tolerance | 2% without visible break |
| Encode latency | < 10 ms (HW) |

## Tests (required)

- Keyframe recovery after simulated loss.
- Resolution/monitor switch mid-stream.
- No memory growth over an 8-hour soak.
- Bandwidth adapts within 1 s of congestion signal.

## Anti-patterns

- Sending raw frames without compression on LAN "because it's fast".
- Blocking on `await` per frame in a single task.
- Unbounded queues.
- Capturing when no permission/viewer.
