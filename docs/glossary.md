# Glossary — Thuật ngữ

| Thuật ngữ | Nghĩa |
|---|---|
| **KVM** | Keyboard/Video/Mouse: dùng chung chuột, bàn phím, màn hình giữa nhiều máy |
| **Edge switching** | Chuyển điều khiển sang máy khác khi con trỏ đi qua mép màn hình |
| **Peer** | Thiết bị ở đầu kia của kết nối |
| **Trust store** | Kho lưu thiết bị đã ghép đôi + fingerprint + quyền |
| **Fingerprint** | Hash SHA-256 của public key/cert, dùng làm danh tính |
| **Pinning** | Chỉ chấp nhận đúng fingerprint đã lưu |
| **PAKE** | Password-Authenticated Key Exchange (ví dụ SPAKE2), chống MITM khi ghép đôi |
| **SAS** | Short Authentication String — chuỗi ngắn để người dùng so sánh |
| **TOFU** | Trust On First Use — tin ngay lần đầu (ta **không** dùng mặc định) |
| **MITM** | Man-in-the-Middle |
| **Permission engine** | Thành phần quyết định quyền theo peer/tính năng/hướng |
| **Grant / Revoke / Request** | Cấp / Thu hồi / Yêu cầu quyền |
| **Fresh peer** | Thiết bị mới ghép đôi, chưa cấp quyền |
| **AEAD** | Authenticated Encryption with Associated Data (AES-GCM, ChaCha20-Poly1305) |
| **HKDF** | HMAC-based Key Derivation Function |
| **QUIC** | Giao thức transport trên UDP, tích hợp TLS 1.3, multiplex |
| **FEC** | Forward Error Correction — sửa mất gói không cần gửi lại |
| **Keyframe** | Khung hình đầy đủ (I-frame) để bắt đầu giải mã |
| **Glass-to-glass** | Độ trễ từ lúc chụp màn hình đến lúc hiển thị ở máy nhận |
| **Adaptive bitrate** | Tự điều chỉnh bitrate theo mạng |
| **IddCx** | Indirect Display Driver (Windows) cho màn hình ảo |
| **WGC / DDA** | Windows Graphics Capture / Desktop Duplication API |
| **ScreenCaptureKit** | API capture màn hình của macOS |
| **PipeWire / portal** | Hệ capture/âm thanh hiện đại trên Linux |
| **uinput / evdev** | Cơ chế thiết bị input ảo/đọc input trên Linux |
| **AccessibilityService** | API Android để thao tác trợ năng (dùng có kiểm soát) |
| **MediaProjection** | API Android để chụp màn hình |
| **ReplayKit** | API iOS để phát/chia sẻ màn hình |
| **ADR** | Architecture Decision Record |
| **Soak test** | Chạy dài để phát hiện rò rỉ/không ổn định |
| **Fail closed** | Khi lỗi/không chắc chắn → từ chối |
