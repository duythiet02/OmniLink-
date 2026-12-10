# 06 — Platform Notes

Ghi chú kỹ thuật theo từng hệ điều hành. Đây là nơi ghi các "cạm bẫy" thực tế.

## Windows

### Capture
- **Windows Graphics Capture (WGC)**: hiện đại, hỗ trợ cửa sổ/màn hình, cần Windows 10 1903+.
- **Desktop Duplication API (DDA)**: nhanh, toàn màn hình, tốt cho game; không hỗ trợ một số cấu hình
  (hybrid GPU, một số chế độ HDR) → cần fallback.
- **HDR/10-bit**: cần chuyển đổi màu cẩn thận trước khi encode.
- Đa màn hình: capture theo từng output.

### Encoder
- NVENC (NVIDIA), AMF (AMD), QSV (Intel) qua FFmpeg.
- Fallback: `libx264`/`libx265`/`libsvtav1`.
- Zero-copy: D3D11 texture → encoder khi có thể.

### Input
- `SendInput` cơ bản; để hỗ trợ game/anti-cheat cần **Interception driver** (ký số, cài có đồng ý).
- Cần phân biệt scancode vs virtual-key; ưu tiên scancode để nhất quán layout.
- UIPI: app quyền thấp không inject vào app quyền cao → helper cần mức quyền phù hợp.

### Virtual display
- **IddCx** (Indirect Display Driver) — driver kernel, cần ký số (EV cert + attestation).
- Cài/gỡ phải sạch; tránh để driver mồ côi sau uninstall.
- Có thể tham khảo mô hình driver ảo mã nguồn mở để học **hành vi**, không copy mã GPL.

### Khác
- Firewall: chỉ mở **Private + LocalSubnet**; không tự đổi phân loại mạng.
- Khởi động cùng Windows: dùng Task Scheduler/registry có thể tắt rõ ràng.
- Ký số: Authenticode (EV khuyến nghị).

## macOS

### Capture
- **ScreenCaptureKit** (macOS 12.3+): chuẩn hiện đại, hiệu năng cao, hỗ trợ audio.
- Cần quyền **Screen Recording** (TCC); hướng dẫn người dùng cấp trong System Settings.
- Không capture được secure input/DRM trong nhiều trường hợp.

### Input
- `CGEvent` để tạo sự kiện; `IOHIDPostEvent` cho mức thấp hơn.
- Cần quyền **Accessibility** và **Input Monitoring** (TCC).
- Không thể điều khiển màn hình khóa/login trong nhiều tình huống.

### Virtual display
- ScreenCaptureKit hỗ trợ cấu hình display ảo trong một số phiên bản; API có thể thay đổi.
- Có giới hạn; phải kiểm thử theo từng phiên bản macOS.

### Khác
- Ký: Developer ID + **notarization**; nếu không, Gatekeeper chặn.
- Sandbox/App Store hạn chế mạnh các API trên → phân phối ngoài App Store.

## Linux

### Capture
- **PipeWire + xdg-desktop-portal** (Wayland): chuẩn; người dùng chọn nguồn qua portal.
- **X11**: XShm/XComposite; đơn giản hơn nhưng dần lỗi thời.
- Hỗ trợ compositor khác nhau → cần nhiều backend.

### Input
- **uinput** (tạo thiết bị ảo) và **evdev** (đọc sự kiện); cần quyền (nhóm `input`, udev rule).
- Wayland chặn tổng hợp input toàn cục ở nhiều compositor → dùng portal/extension khi có.
- Cần xử lý cả X11 và Wayland; không giả định một môi trường.

### Virtual display
- **wlroots**: virtual output (rất tốt cho Sway/Hyprland).
- **X11**: RandR virtual screen.
- GNOME/KDE có cách riêng; độ phủ không đồng đều.

### Khác
- Đóng gói: AppImage/Flatpak/deb/rpm; chú ý quyền truy cập thiết bị trong sandbox.
- Ký gói tùy distro; AppImage có thể ký riêng.

## Android

### Capture
- **MediaProjection** + foreground service; người dùng đồng ý mỗi phiên (hoặc lưu token có giới hạn).
- Android 14+ yêu cầu `mediaProjection` foreground service type.

### Input
- **AccessibilityService** để thực hiện cử chỉ/nhập liệu trong phạm vi cho phép; không phải mọi app.
- Không có quyền inject toàn hệ thống như desktop.

### File
- **Storage Access Framework** (SAF) cho thư mục người dùng chọn; scoped storage.

### Khác
- Pin/kết nối nền bị OS hạn chế; cần hướng dẫn tắt tối ưu pin cho app.
- Ký APK/AAB; phân phối ngoài Play cần bật "unknown sources".

## iOS

### Capture
- **ReplayKit** broadcast extension để chia sẻ màn hình; cần người dùng khởi động broadcast.
- Không có điều khiển chuột/phím toàn hệ thống.

### File
- Document picker / share sheet; sandbox nghiêm ngặt.

### Khác
- Định vị rõ: **viewer/receiver**, không phải controller.
- Ký: Apple Developer + provisioning; TestFlight/App Store hoặc sideload có giới hạn.

## Bảng tóm tắt rủi ro theo OS

| OS | Rủi ro chính | Ghi chú |
|---|---|---|
| Windows | Driver ký số, UIPI, anti-cheat | Interception/IddCx cần chứng chỉ |
| macOS | TCC permissions, notarization | Nhiều hộp thoại quyền |
| Linux | Phân mảnh Wayland/X11 | Nhiều backend |
| Android | Giới hạn Accessibility/MediaProjection | OEM khác nhau |
| iOS | Hạn chế hệ thống | Chỉ viewer |
