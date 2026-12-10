# 04 — Feature Matrix theo nền tảng

Ký hiệu: ✅ đầy đủ · 🟡 hạn chế · ⛔ không khả thi/không hỗ trợ · 🚧 theo lộ trình

| Tính năng | Windows | macOS | Linux | Android | iOS |
|---|---|---|---|---|---|
| Discovery mDNS + IP thủ công | ✅ | ✅ | ✅ | ✅ | ✅ |
| Ghép đôi SAS/QR | ✅ | ✅ | ✅ | ✅ | ✅ |
| Transport mã hóa | ✅ | ✅ | ✅ | ✅ | ✅ |
| Clipboard text | ✅ | ✅ | ✅ | ✅ | 🟡 |
| Clipboard ảnh | ✅ | ✅ | ✅ | 🟡 | 🟡 |
| Gửi/nhận file | ✅ | ✅ | ✅ | ✅ | 🟡 |
| Chuột/bàn phím: **phát** (điều khiển máy khác) | ✅ | ✅ | ✅ | ⛔¹ | ⛔ |
| Chuột/bàn phím: **nhận** (bị điều khiển) | ✅ | ✅ | ✅ | 🟡² | ⛔ |
| Edge switching (qua mép màn hình) | ✅ | ✅ | ✅ | ⛔ | ⛔ |
| Xem màn hình máy khác | ✅ | ✅ | ✅ | ✅ | ✅ |
| Điều khiển màn hình máy khác | ✅ | ✅ | ✅ | 🟡² | ⛔ |
| Chia sẻ màn hình của mình | ✅ | ✅ | ✅ | ✅³ | 🟡⁴ |
| Màn hình phụ (extend) | ✅⁵ | 🟡⁶ | 🟡⁷ | ⛔ | ⛔ |
| Âm thanh | ✅ | ✅ | ✅ | 🟡 | 🟡 |
| Thông báo | ✅ | ✅ | ✅ | ✅ | 🟡 |
| Camera / mic | ✅ | ✅ | ✅ | ✅ | 🟡 |
| Ngắt khẩn cấp | ✅ | ✅ | ✅ | ✅ | ✅ |
| Chạy nền/tray | ✅ | ✅ | ✅ | ✅ | ⛔ |

Ghi chú:

1. Android không thể giả lập chuột/phím toàn hệ thống cho máy khác như desktop; chỉ điều khiển trong
   phạm vi app hoặc qua Accessibility cho chính máy đó.
2. Android nhận điều khiển cần `AccessibilityService`; phạm vi và độ tin cậy tùy OEM/phiên bản.
3. Android chia sẻ màn hình qua `MediaProjection` (có hộp thoại đồng ý mỗi phiên).
4. iOS chia sẻ màn hình qua ReplayKit broadcast; không điều khiển được toàn hệ thống.
5. Windows dùng IddCx virtual display driver (cần ký số).
6. macOS dùng ScreenCaptureKit + virtual display; phụ thuộc phiên bản OS.
7. Linux: Wayland (wlroots) hoặc X11 RandR; độ phủ tùy compositor.

## Ma trận quyền mặc định

| Quyền | Mặc định | Ghi chú |
|---|---|---|
| input | off | bật thủ công trên máy nhận |
| screen_view | off | |
| screen_control | off | cảnh báo mạnh khi bật |
| clipboard_out / in | off | |
| file_send / receive | off | |
| audio_out / in | off | |
| camera / mic | off | |
| notifications | off | |

## Nguyên tắc trung thực

Không hứa tính năng mà nền tảng không cho phép. UI phải hiển thị rõ "không hỗ trợ trên thiết bị này"
thay vì giả vờ hoạt động. Ma trận này là nguồn sự thật; cập nhật khi thêm tính năng.
