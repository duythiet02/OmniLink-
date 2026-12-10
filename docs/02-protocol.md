# 02 — Protocol

> Nguyên tắc: **rõ ràng, có phiên bản, kiểm tra biên, fail closed**. Mọi trường từ mạng là dữ liệu
> không tin cậy cho đến khi xác thực xong.

## 1. Tổng quan tầng

```text
Application   : channels (input, video, file, clipboard, audio, control)
Serialization : protobuf (prost) + 1 byte version
Framing       : length-prefixed, max frame size
Transport     : QUIC (quinn), TLS 1.3, ALPN = "omnilink/1"
Discovery     : mDNS (_omnilink._udp.local) + manual host:port
Identity      : self-signed cert per device, pinned by SHA-256 fingerprint
```

## 2. Discovery

### 2.1 mDNS
- Service: `_omnilink._udp.local`
- TXT: `v=1`, `id=<device-id>`, `name=<friendly>`, `os=<win|mac|linux|android|ios>`,
  `pk=<short fingerprint>` (không phải khóa bí mật), `port=<udp>`.
- Không quảng bá thông tin nhạy cảm khác. Tên hiển thị do người dùng đặt.

### 2.2 Manual IP
- Nhập `host` hoặc `host:port`. Dùng khi mDNS bị chặn (Wi-Fi khách, VLAN).
- Không tự động quét toàn dải mạng; chỉ kết nối endpoint người dùng chỉ định (tránh hành vi giống worm).

### 2.3 Chống lạm dụng discovery
- Giới hạn tần suất phản hồi; bỏ qua gói sai định dạng; giới hạn kích thước.
- Không tiết lộ danh sách thiết bị đã ghép cho thiết bị chưa xác thực.

## 3. Định danh & tin cậy

- Mỗi thiết bị tạo **cặp khóa** khi cài; `device_id = SHA-256(public_key)[..16]`.
- Chứng chỉ tự ký chứa public key; **fingerprint SHA-256** là danh tính.
- Trust store lưu: `device_id`, fingerprint, tên, OS, quyền đã cấp, thời điểm.
- Kết nối chỉ được chấp nhận nếu fingerprint khớp bản ghi tin cậy (hoặc đang trong luồng ghép đôi).

## 4. Bắt tay (handshake)

```text
Client                                   Server
  |-- ClientHello {v, device_id, cert, nonce} -->|
  |<-- ServerHello {v, device_id, cert, nonce} --|
  |   (both verify cert fingerprint if known)    |
  |-- Finished (TLS 1.3) ----------------------->|
  |<-- Finished --------------------------------|
```

- QUIC + TLS 1.3 đảm nhận mã hóa/xác thực kênh; ta **ghim** fingerprint ở tầng ứng dụng để chống
  cert lạ dù CA tin cậy.
- Nếu thiết bị chưa tin cậy: chuyển sang **luồng ghép đôi** (mục 5). Không mở kênh dữ liệu trước khi
  ghép đôi xong.
- Chống downgrade: chỉ chấp nhận `omnilink/1`; từ chối phiên bản thấp hơn hoặc ALPN khác.

## 5. Ghép đôi (pairing)

Mục tiêu: hai máy thiết lập tin cậy **có xác nhận của con người**, chống kẻ đứng giữa (MITM).

### 5.1 Cách A — SAS (Short Authentication String)
1. Hai máy trao đổi khóa tạm qua kênh chưa tin cậy.
2. Dùng **PAKE** (ví dụ SPAKE2) để dẫn xuất khóa phiên; hiển thị **6 chữ số SAS** (hoặc 4 từ) trên cả hai.
3. Người dùng so sánh và bấm "Khớp" trên **cả hai** máy.
4. Nếu khớp → lưu fingerprint vào trust store; nếu không → hủy, xóa khóa tạm.

### 5.2 Cách B — QR
- Máy A hiển thị QR chứa `device_id + public key + one-time token (hết hạn ngắn)`.
- Máy B quét → xác nhận → hai bên lưu fingerprint.
- Token dùng một lần, hết hạn ≤ 120 giây, ràng buộc theo phiên.

### 5.3 Quy tắc
- **Không** tin cậy tự động (TOFU) mà không hiển thị xác nhận.
- Ghép đôi thất bại quá N lần → khóa tạm thời (rate-limit), không khóa vĩnh viễn thiết bị của chủ.
- Có thể thu hồi (revoke) thiết bị bất cứ lúc nào; thu hồi xóa khóa + quyền + phiên.

## 6. Framing

```text
+--------+--------+-------------------+
| ver(1) | type(1)| len(u32, big-end) | payload...
+--------+--------+-------------------+
```

- `len` tối đa cấu hình (ví dụ 1 MiB cho control; video dùng datagram riêng).
- Decoder phải kiểm tra `len`, `ver`, `type` trước khi đọc payload; lỗi → đóng kết nối.
- Mọi decoder có fuzz target.

## 7. Kênh (channels)

| Kênh | Kiểu | Tin cậy | Ghi chú |
|---|---|---|---|
| `control` | stream | Có | Ghép đôi, quyền, trạng thái, ping |
| `input` | stream | Có, thứ tự | Sự kiện chuột/phím đã chuẩn hóa |
| `video` | datagram + stream | Một phần | Keyframe qua stream; frame phụ thuộc qua datagram |
| `file` | stream | Có | Chunk + hash + resume |
| `clipboard` | stream | Có | Có thể nén; giới hạn kích thước |
| `audio` | datagram | Một phần | Opus; chịu mất gói |
| `bulk` | stream | Có | Tác vụ phụ (log, ảnh thumbnail) |

- Mỗi kênh có **ID** trong header khi multiplex; hoặc dùng nhiều QUIC stream/datagram context.
- Kênh dữ liệu chỉ mở sau khi permission tương ứng được cấp **cục bộ**.

## 8. Thông điệp control (ví dụ schema)

```protobuf
message Hello {
  uint32 version = 1;
  string device_id = 2;
  string name = 3;
  string os = 4;
  bytes cert_fingerprint = 5;
  bytes nonce = 6;
}

message PermissionState {
  string feature = 1;    // "input", "screen_view", ...
  string direction = 2;  // "out" | "in"
  bool enabled = 3;
}

message PermissionRequest {   // peer -> local: xin quyền, KHÔNG tự bật
  string feature = 1;
  string direction = 2;
  string reason = 3;
}

message PermissionRevoke {    // peer -> local: thu hồi, luôn được chấp nhận
  string feature = 1;
  string direction = 2;
}
```

Quy tắc: `PermissionState.enabled = true` **chỉ** được sinh ra bởi hành động cục bộ của máy nhận.
Message từ peer cố đặt `true` → bị từ chối và ghi cảnh báo.

## 9. Vòng đời phiên

```text
IDLE → DISCOVERED → PAIRING → CONNECTED(handshake) → READY
     → (permission changes) → SUSPENDED (mất mạng) → RECONNECTING → READY
     → CLOSED / REVOKED
```

- Mất kết nối: quyền `input`, `screen_*` mặc định **tắt** cho đến khi kết nối lại và người dùng
  bật lại (cấu hình được: "giữ quyền khi kết nối lại" mặc định **tắt**).
- `CLOSED` xóa trạng thái tạm; trust store giữ nguyên.

## 10. Phiên bản & tương thích

- `version` tăng khi thay đổi không tương thích.
- Bắt tay từ chối `version` không nằm trong tập hỗ trợ; hiển thị "cần cập nhật".
- Thêm trường protobuf mới (không xóa/đổi nghĩa trường cũ) được phép trong cùng major.
- Không bao giờ thương lượng xuống plaintext.

## 11. Lỗi & giới hạn

- Mã lỗi rõ ràng: `AUTH_FAILED`, `PERMISSION_DENIED`, `VERSION_UNSUPPORTED`, `BAD_FRAME`,
  `RATE_LIMITED`, `PEER_BUSY`.
- Giới hạn: kích thước frame, số kênh, tốc độ ghép đôi, kích thước clipboard/file, số kết nối đồng thời.
- Mọi giới hạn cấu hình được, có giá trị mặc định an toàn.
