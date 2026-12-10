# 05 — Roadmap

> Mỗi milestone có **tiêu chí hoàn thành đo được**. Không sang milestone sau khi chưa đạt.
> Ưu tiên dọc: làm mỏng nhưng **chạy thật** từ đầu đến cuối, rồi mở rộng.

## M0 — Nền móng (1–2 tuần)

**Mục tiêu**: repo chạy được, CI xanh, có crate protocol tối thiểu.

- [ ] Cargo workspace + `omnilink-proto` với kiểu message cơ bản + test decode.
- [ ] Tauri app khung hiển thị "OmniLink" + tray.
- [ ] `scripts/check.ps1` chạy format/lint/test.
- [ ] GitHub Actions: build + test trên Windows/macOS/Linux (matrix, phần chưa hỗ trợ có thể skip).
- [ ] ADR 0001–0003.
- [ ] `.gitignore`, `.editorconfig`, quy ước commit.

**Exit**: `cargo test`, `clippy -D warnings`, `pnpm lint` xanh; CI xanh; app khung mở được.

## M1 — Kết nối tin cậy (2–3 tuần)

**Mục tiêu**: hai máy tìm thấy nhau, ghép đôi, kết nối mã hóa, quyền khung.

- [ ] Discovery mDNS + nhập IP.
- [ ] Pairing SAS (SPAKE2) **và** QR one-time.
- [ ] Transport QUIC + TLS 1.3 + ghim fingerprint.
- [ ] Trust store (mã hóa theo OS) + revoke.
- [ ] Permission engine + UI cấp quyền (chưa có tính năng thật).
- [ ] Test: MITM giả lập bị chặn; grant từ peer bị từ chối; revoke được chấp nhận.

**Exit**: ghép đôi hai máy thật trong LAN < 30s; kết nối lại < 3s; test bảo mật xanh.

## M2 — Clipboard + File (2 tuần)

- [ ] Kênh `clipboard` text + ảnh (giới hạn), privacy pause.
- [ ] Kênh `file`: offer/accept, chunk, SHA-256, resume, atomic rename.
- [ ] UI: kéo–thả, tiến trình, hủy, lịch sử nhận.
- [ ] Chống path traversal/symlink; giới hạn kích thước.

**Exit**: gửi file 5 GB qua LAN có resume khi rút mạng; clipboard hai chiều đúng quyền.

## M3 — KVM (3–4 tuần)

- [ ] Capture input cục bộ (Windows/macOS/Linux) + chuẩn hóa scancode.
- [ ] Helper inject theo OS (Windows SendInput/Interception; macOS CGEvent; Linux uinput/evdev).
- [ ] Edge switching + bố cục nhiều màn hình + hotkey đổi máy.
- [ ] Ngắt khẩn cấp toàn cục.
- [ ] Chỉ báo "đang điều khiển / đang bị điều khiển".
- [ ] Test: không rớt phím; chuyển máy < 100ms; ngắt khẩn cấp luôn hoạt động.

**Exit**: dùng thật 2 máy Windows cạnh nhau 1 ngày; độ trễ input p95 < 15ms.

## M4 — Màn hình: xem & điều khiển (4–6 tuần)

- [ ] Capture (WGC/DDA, ScreenCaptureKit, PipeWire/Portal).
- [ ] Encode GPU (NVENC/AMF/QSV/VideoToolbox/VAAPI) + fallback phần mềm.
- [ ] Packetize + FEC + adaptive bitrate; keyframe qua stream.
- [ ] Decode + present; chọn monitor; fullscreen/window.
- [ ] Điều khiển từ xa qua quyền `screen_control` + `input`.
- [ ] Đo glass-to-glass; hiển thị thống kê khi bật debug.

**Exit**: 1080p60 < 50ms p95 trên LAN dây; mất gói 2% vẫn dùng được; không rò rỉ bộ nhớ 8h.

## M5 — Màn hình phụ (4–8 tuần, rủi ro cao)

- [ ] Windows IddCx virtual display driver (ký số) + đăng ký/hủy có đồng ý.
- [ ] macOS virtual display qua ScreenCaptureKit (nếu khả thi theo OS).
- [ ] Linux wlroots virtual output / X11 RandR.
- [ ] UI: thêm/bớt màn hình ảo, độ phân giải, vị trí trong bố cục.
- [ ] Gỡ cài đặt sạch; không để driver mồ côi.

**Exit**: PC Windows + laptop làm màn hình phụ, kéo cửa sổ qua lại mượt; gỡ cài đặt không lỗi.

## M6 — Mobile + hoàn thiện (4–6 tuần)

- [ ] Android: gửi màn hình (MediaProjection), điều khiển (Accessibility), file.
- [ ] iOS: viewer/nhận file ở mức cho phép.
- [ ] Ký số: Authenticode, Developer ID + notarize, gói Linux, APK/IPA.
- [ ] Updater: manifest ký + SHA-256, không auto-install upstream.
- [ ] Đa ngôn ngữ (vi, en), accessibility, tài liệu người dùng.

**Exit**: bản cài đặt ký số trên từng nền tảng; cập nhật được xác minh; hướng dẫn sử dụng.

## Thứ tự ưu tiên nếu thời gian hạn chế

1. M0 → M1 → M3 (KVM là giá trị cốt lõi bạn cần nhất).
2. M2 (file/clipboard) song song nếu có người làm UI.
3. M4 (màn hình) sau khi KVM ổn định.
4. M5 (màn hình phụ) chỉ khi thực sự cần.
5. M6 hoàn thiện dần.

## Định nghĩa "xong" toàn dự án

- Tất cả invariant bảo mật được kiểm thử tự động.
- Có ít nhất một bản build ký số cho mỗi nền tảng chính.
- Tài liệu người dùng + khắc phục sự cố.
- Không có TODO bảo mật mở.
