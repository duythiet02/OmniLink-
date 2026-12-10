# 01 — Architecture

## 1. Sơ đồ thành phần

```text
┌──────────────────────────────────────────────────────────────┐
│                        UI process (Tauri)                     │
│  React + TypeScript · tray · settings · pair dialog · viewer  │
└───────────────────────────┬──────────────────────────────────┘
                            │  local IPC (named pipe / UDS)
                            │  + per-launch token, sender-checked
┌───────────────────────────▼──────────────────────────────────┐
│                     Core daemon (Rust)                        │
│                                                               │
│  ┌────────────┐  ┌────────────┐  ┌──────────────────────────┐ │
│  │ discovery  │  │  pairing   │  │  trust store (encrypted) │ │
│  └─────┬──────┘  └─────┬──────┘  └────────────┬─────────────┘ │
│        └───────────────┴──────────────────────┘               │
│                        │                                       │
│              ┌─────────▼─────────┐                             │
│              │   session engine   │  permissions per peer      │
│              └─────────┬─────────┘                             │
│                        │                                       │
│        ┌───────────────┼───────────────┬───────────────┐       │
│        ▼               ▼               ▼               ▼       │
│   input channel   video channel   file channel   clipboard/audio│
│        │               │               │               │       │
│        ▼               ▼               ▼               ▼       │
│   transport (QUIC + TLS 1.3, pinned cert) ────────────────► peer │
└────────┬───────────────────────┬───────────────────────────────┘
         │                       │
┌────────▼─────────┐   ┌─────────▼──────────────┐
│ privileged helper │   │ capture / encode /     │
│ (input injection) │   │ virtual display        │
└───────────────────┘   └────────────────────────┘
```

## 2. Ranh giới tin cậy

| Thành phần | Quyền | Ghi chú |
|---|---|---|
| UI (Tauri webview) | Thấp | Không bao giờ inject input; chỉ gọi IPC đã kiểm tra |
| Core daemon | Trung bình | Mạng, quyền, trạng thái phiên |
| Privileged helper | Cao (input) | Bề mặt nhỏ, chỉ nhận lệnh đã xác thực từ daemon |
| Capture/encode | Trung bình | Đọc màn hình; chạy trong daemon hoặc process riêng |
| Virtual display driver | Rất cao (kernel) | Ký số; cài có đồng ý; bề mặt tối thiểu |
| Peer từ xa | Không tin | Mọi thứ phải qua permission engine + xác thực |

Nguyên tắc: **quyền cao nhất nằm ở thành phần nhỏ nhất**.

## 3. Lựa chọn công nghệ

| Lớp | Chọn | Lý do | Thay thế |
|---|---|---|---|
| Core | Rust + Tokio | An toàn bộ nhớ, async, đa nền tảng | Go (đơn giản hơn, kém kiểm soát FFI) |
| Transport | QUIC (quinn) + TLS 1.3, cert tự ký ghim | Mã hóa, multiplex, datagram độ trễ thấp | Noise XX trên UDP |
| Serialization | Protobuf (prost) + version byte | Tiến hóa schema, bindings đa ngôn ngữ | bincode (nhanh, kém linh hoạt) |
| Desktop UI | Tauri v2 + React/TS | Nhẹ, UI đa nền tảng, backend Rust | Native per-OS |
| Video | Hardware encode qua FFmpeg; fallback x264/x265/AV1 | Chất lượng/độ trễ | WebRTC (nặng signaling) |
| Mobile | Android Kotlin; iOS Swift | API hệ điều hành | Flutter (khó tiếp cận API sâu) |
| Build | Cargo + pnpm + GitHub Actions | Chuẩn ngành | — |

## 4. Luồng dữ liệu chính

### 4.1 KVM (input)

```text
[local capture] → normalize event (scancode) → edge/route decision
   → if local: inject locally (no-op)
   → if remote: send on input channel (ordered, reliable)
[peer] → permission check `input` → helper.inject(event) → OS
```

- Input cần **độ trễ thấp và thứ tự**: dùng QUIC stream tin cậy, ưu tiên cao.
- Sự kiện phải **nhỏ, gộp** (batch khi di chuyển chuột) để giảm overhead.
- **Không bao giờ** gửi input khi quyền `input` đang tắt hoặc phiên chưa xác thực.

### 4.2 Video (remote view)

```text
[capture] → GPU convert → encode (HW) → frame packetize + FEC
   → QUIC datagram (hoặc stream cho keyframe)
[peer] → reassemble → decode (HW) → present
```

- Keyframe qua stream tin cậy; frame phụ thuộc qua datagram (chấp nhận mất).
- Adaptive bitrate dựa trên RTT/loss/queue.
- Ưu tiên độ trễ hơn chất lượng khi mạng kém (configurable).

### 4.3 File

```text
offer(metadata: name,size,sha256) → accept/deny (permission `file_receive`)
   → chunks (stream, backpressure) → hash verify → atomic rename
```

- Resume bằng offset + hash từng phần.
- Không theo symlink; giới hạn kích thước/đường dẫn; tên file được làm sạch.

### 4.4 Clipboard

- Chỉ đồng bộ khi quyền `clipboard_out`/`clipboard_in` bật.
- Giới hạn kích thước, loại MIME; có thể tạm dừng ("privacy pause").
- Không ghi nội dung clipboard vào log.

## 5. Mô hình tiến trình & luồng

- **Daemon**: một Tokio runtime đa luồng; mỗi kênh là task riêng; backpressure qua bounded channel.
- **UI**: process riêng (Tauri), giao tiếp IPC nội bộ.
- **Helper**: process riêng chạy quyền cao; giao tiếp IPC nội bộ có token; chỉ nhận lệnh inject đã ký/phiên.
- **Capture**: có thể chạy trong daemon; nếu API yêu cầu main-thread/OS loop thì tách process phụ.
- Tuyệt đối không block runtime bằng I/O đồng bộ; dùng `spawn_blocking` khi cần.

## 6. Lưu trữ & cấu hình

- Thư mục dữ liệu riêng theo OS (`%APPDATA%\OmniLink`, `~/Library/Application Support/OmniLink`,
  `~/.local/share/omnilink`, thư mục app trên mobile).
- **Trust store mã hóa** (khóa bảo vệ bởi OS keychain/DPAPI/Keychain/Keystore khi có).
- Cấu hình tách khỏi dữ liệu nhạy cảm; không lưu token dạng plaintext.
- Mọi thay đổi cấu hình qua lớp `settings` có `normalize()` + validation.

## 7. IPC nội bộ (UI ↔ daemon)

- Named pipe (Windows) / Unix domain socket (macOS/Linux), quyền hạn chế theo user.
- Token ngẫu nhiên mỗi lần chạy; UI nhận qua kênh khởi tạo an toàn.
- Mỗi lệnh có schema rõ ràng; **kiểm tra nguồn gửi**; từ chối lệnh đặc quyền nếu không đúng phiên.
- Không expose IPC ra mạng.

## 8. Xử lý lỗi & phục hồi

- Lỗi mạng → trạng thái `reconnecting`, backoff lũy tiến, không mất dữ liệu file (resume).
- Mất phiên → thu hồi quyền theo chính sách (mặc định: input/screen tắt khi mất kết nối).
- Crash helper → daemon phát hiện, tạm dừng điều khiển từ xa, báo UI.
- Mọi lỗi bảo mật → **fail closed**, ghi log không chứa nội dung nhạy cảm.

## 9. Khả năng quan sát (local-only)

- Log cục bộ có mức (error/warn/info/debug), xoay vòng, không chứa nội dung clipboard/phím/file.
- Trang "Activity" hiển thị: ai đang kết nối, quyền nào đang bật, lịch sử ngắn.
- Không telemetry. Người dùng có thể xuất log để tự debug.

## 10. Hiệu năng

- Zero-copy/zero-copy-ish trên đường video khi có thể (GPU texture → encoder).
- Tránh cấp phát trong hot path input/video; dùng buffer pool.
- Đo liên tục: RTT, jitter, loss, encode/decode time, queue length; hiển thị khi bật debug.

## 11. Mở rộng

- Thêm tính năng = thêm kênh/khe mới trong `session engine` + quyền mới trong permission engine.
- Protocol có version byte; bắt tay thương lượng phiên bản; từ chối phiên bản không hỗ trợ.
