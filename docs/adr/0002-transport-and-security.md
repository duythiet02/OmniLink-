# ADR 0002 — Transport & security model

- **Trạng thái**: Accepted
- **Ngày**: 2026-12-10
- **Người quyết định**: chủ dự án

## Bối cảnh

Cần transport mã hóa, xác thực, độ trễ thấp, multiplex nhiều kênh (input, video, file, clipboard,
audio) trong LAN, chống MITM/downgrade, và dễ triển khai đúng cách. Không có backend.

## Quyết định

- **Transport**: QUIC (`quinn`) + TLS 1.3 (`rustls`), ALPN `omnilink/1`.
  - Chứng chỉ tự ký mỗi thiết bị; **ghim fingerprint SHA-256** ở tầng ứng dụng.
  - Datagram cho video/audio; stream tin cậy cho input/file/control.
- **Ghép đôi**: PAKE (SPAKE2) + SAS hiển thị hai phía; hoặc QR one-time token.
- **Quyền**: permission engine tập trung; peer chỉ revoke/request.
- **Cập nhật**: manifest ký (Ed25519) + SHA-256, HTTPS bắt buộc.
- **Không** dùng WebRTC ở bản đầu (giảm phức tạp signaling, kiểm soát LAN-only tốt hơn).

## Các lựa chọn đã cân nhắc

| Lựa chọn | Ưu | Nhược |
|---|---|---|
| QUIC + TLS + pinning (chọn) | Multiplex, mã hóa chuẩn, datagram | Cần hiểu QUIC |
| Noise XX trên UDP tự viết | Nhẹ, kiểm soát | Tự lo reliability/congestion → rủi ro |
| WebRTC | Video mạnh, ICE | Signaling/STUN phức tạp; khó LAN-only thuần |
| TLS thường (TCP) | Đơn giản | Head-of-line blocking; kém cho video |
| Plaintext + token | Nhanh làm | Không chấp nhận được |

## Hệ quả

- Tích cực: bảo mật chuẩn, hiệu năng tốt, một transport cho mọi kênh.
- Tiêu cực: phải quản lý chứng chỉ/pinning cẩn thận; debug QUIC khó hơn TCP.
- Bắt buộc: test MITM/downgrade; fuzz decoder; không có chế độ plaintext trong bản phát hành.

## Tham chiếu

- `docs/02-protocol.md`, `docs/03-security.md`.
