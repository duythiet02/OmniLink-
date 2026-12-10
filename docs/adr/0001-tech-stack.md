# ADR 0001 — Tech stack

- **Trạng thái**: Accepted
- **Ngày**: 2026-12-10
- **Người quyết định**: chủ dự án

## Bối cảnh

Cần ứng dụng đa nền tảng (Windows, macOS, Linux, Android, iOS) với:
hiệu năng thấp trễ cho KVM/video, tiếp cận API hệ điều hành sâu (capture, input injection,
virtual display), và bề mặt bảo mật kiểm soát được. Chủ yếu một người phát triển.

## Quyết định

- **Core/transport**: Rust + Tokio. Lý do: an toàn bộ nhớ, async tốt, FFI rõ ràng, hệ sinh thái
  mạng/crypto trưởng thành (`quinn`, `rustls`, `snow`).
- **Desktop UI**: Tauri v2 + React/TypeScript. Lý do: nhẹ hơn Electron, backend Rust, UI đa nền tảng.
- **Capture/encode**: API native + FFmpeg cho hardware encode.
- **Input injection**: helper riêng từng OS, quyền tối thiểu.
- **Mobile**: Android Kotlin; iOS Swift. Lý do: cần API sâu, framework cross-platform khó tiếp cận.
- **Build**: Cargo workspace + pnpm + GitHub Actions.

## Các lựa chọn đã cân nhắc

| Lựa chọn | Ưu | Nhược |
|---|---|---|
| Rust + Tauri (chọn) | An toàn, nhẹ, một ngôn ngữ core | Đường cong học; FFI cho mobile |
| C++/Qt | Hiệu năng, native | An toàn bộ nhớ kém; phức tạp |
| Go + Wails | Đơn giản, build nhanh | FFI/GPU yếu hơn; GC trong hot path |
| Electron + Node | Nhanh làm UI | Nặng, bảo mật IPC phức tạp |
| Flutter toàn bộ | Một codebase UI | Khó API capture/input sâu |
| WebRTC sẵn | Video mạnh | Signaling phức tạp; khó kiểm soát LAN-only |

## Hệ quả

- Tích cực: kiến trúc rõ, bảo mật dễ kiểm soát, hiệu năng cao.
- Tiêu cực: cần viết FFI/helper cho từng OS; mobile làm riêng.
- Tiếp theo: dựng workspace + Tauri khung ở M0; benchmark encoder sớm ở M4.
