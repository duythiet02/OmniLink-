# 03 — Security

> Tài liệu này là **hợp đồng bảo mật**. Mọi PR phải đối chiếu. Nếu không thỏa mãn, dừng lại.

## 1. Mô hình mối đe dọa (tóm tắt STRIDE)

| Mối đe dọa | Kịch bản | Kiểm soát |
|---|---|---|
| **S**poofing | Thiết bị lạ giả làm máy đã ghép | Ghim fingerprint; SAS/QR khi ghép; từ chối cert lạ |
| **T**ampering | Sửa gói tin / file / bản cập nhật | TLS 1.3 + AEAD; SHA-256 file; chữ ký update |
| **R**epudiation | Chối đã gửi lệnh | Nhật ký hoạt động cục bộ (không nội dung) |
| **I**nformation disclosure | Nghe lén màn hình/clipboard/file | Mã hóa end-to-end; không log nội dung |
| **D**enial of service | Gửi rác làm treo app | Giới hạn kích thước/tần suất; decoder chống lỗi; rate-limit pairing |
| **E**levation of privilege | Peer tự bật quyền điều khiển | Permission engine; peer chỉ được revoke/request |

Bổ sung: **kẻ tấn công có quyền truy cập vật lý/mạng LAN** (phổ biến với "chỉ LAN") được coi là
**không tin cậy**; không dựa vào "mạng nội bộ là an toàn".

## 2. Bất biến bảo mật (bắt buộc)

1. **Xác thực hai chiều** trước khi mở bất kỳ kênh dữ liệu nào.
2. **Mã hóa toàn bộ** kênh ứng dụng; không có chế độ plaintext, không "tắt TLS để debug" trong bản phát hành.
3. **Ghim danh tính** theo fingerprint; thay đổi khóa phải yêu cầu ghép đôi lại.
4. **Quyền do máy nhận**: `false → true` chỉ qua UI cục bộ; peer chỉ `true → false` hoặc "request".
5. **Mặc định đóng** cho thiết bị mới: mọi quyền tắt.
6. **Ngắt khẩn cấp** hoạt động cả khi UI treo (hotkey toàn cục, xử lý ở daemon/helper).
7. **Cập nhật có xác minh**: HTTPS + kích thước + SHA-256 + chữ ký (khuyến nghị). Thiếu → từ chối.
8. **Không tự thay đổi firewall/phân loại mạng**; mọi thay đổi hệ thống cần đồng ý rõ ràng.
9. **IPC nội bộ được kiểm tra nguồn**; chặn navigation/webview/popup ngoài mong đợi.
10. **Fail closed** với mọi lỗi xác thực/quyền.

## 3. Quản lý khóa

- Sinh khóa bằng CSPRNG của OS/thư viện (`getrandom`, `OsRng`).
- Khóa riêng lưu trong kho bảo vệ OS khi có thể:
  - Windows: DPAPI (per-user) hoặc Credential Manager.
  - macOS: Keychain.
  - Linux: Secret Service (libsecret) hoặc file quyền `0600` nếu không có.
  - Android: Android Keystore. iOS: Keychain.
- Không đưa khóa vào log, crash report, hay IPC trả về UI.
- Xoay khóa = ghép đôi lại; thu hồi thiết bị xóa khóa liên quan.
- Không có "khóa chung toàn cục" dùng lại giữa các cặp thiết bị.

## 4. Bảo mật ghép đôi

- Dùng PAKE (SPAKE2) hoặc QR one-time token; **không** truyền khóa bí mật dạng plaintext.
- SAS hiển thị trên **cả hai** máy; chỉ lưu tin cậy khi cả hai xác nhận.
- Token QR: một lần, hết hạn ngắn (≤120s), ràng buộc phiên.
- Rate-limit: sau N lần sai → tạm khóa (ví dụ 60s), tăng dần; không khóa vĩnh viễn thiết bị chủ.
- Khi ghép đôi, **chưa cấp quyền nào**; người dùng bật từng quyền sau.

## 5. Permission engine (hợp đồng)

### 5.1 Tính năng & hướng
`input`, `screen_view`, `screen_control`, `clipboard_out`, `clipboard_in`, `file_send`,
`file_receive`, `audio_out`, `audio_in`, `camera`, `mic`, `notifications`.

### 5.2 Ma trận chuyển trạng thái

| Từ → Đến | Ai được phép | Ghi chú |
|---|---|---|
| off → on | **UI cục bộ** | Hiển thị cảnh báo; có thể yêu cầu xác nhận cho quyền nguy hiểm |
| on → off | UI cục bộ **hoặc peer (revoke)** | Luôn chấp nhận revoke |
| request | peer | Hiện prompt; **không** tự bật |
| persist | — | Quyền lưu theo peer; mặc định không giữ `input`/`screen_control` sau khi ngắt |

### 5.3 Quy tắc
- Permission engine là **cửa duy nhất**; không có đường tắt.
- Mọi message `pair.sync`/`PermissionState(true)` từ peer → **bị loại bỏ** (hoặc chuyển thành request).
- Khi mất phiên: `input`, `screen_control`, `camera`, `mic` → off (mặc định).
- Có "privacy pause" tạm dừng clipboard/notifications mà không đổi cấu hình.

### 5.4 Kiểm thử bắt buộc
- Fresh peer → tất cả off.
- Peer gửi grant → bị từ chối, có cảnh báo.
- Peer gửi revoke → được chấp nhận.
- Reconnect → theo chính sách (mặc định off cho quyền nguy hiểm).
- Revoke thiết bị → xóa toàn bộ quyền + khóa + phiên.

## 6. Bảo mật input/injection

- Helper chạy quyền tối thiểu cần thiết; không chạy full admin nếu không cần.
- Helper chỉ nhận lệnh từ daemon qua IPC nội bộ đã xác thực; từ chối lệnh khi phiên không `READY`.
- Chỉ inject khi quyền `input` bật và người dùng đang trong phiên.
- **Ngắt khẩn cấp**: hotkey toàn cục (ví dụ `Ctrl+Alt+Shift+Esc` cấu hình được) → dừng input ngay,
  hiển thị thông báo, đặt phiên về trạng thái cần bật lại thủ công.
- Không lưu chuỗi phím; không keylog.

## 7. Bảo mật màn hình

- Chỉ capture khi quyền `screen_view`/`screen_control` bật.
- Hiển thị chỉ báo rõ ràng trên máy bị chia sẻ (tray/chấm đỏ) khi đang chia sẻ.
- Có thể loại trừ cửa sổ nhạy cảm (DRM/secure windows) theo khả năng OS.
- Không gửi frame khi không có người xem hoặc khi tạm dừng.

## 8. File & clipboard

- File: kiểm tra tên (path traversal), không theo symlink, giới hạn kích thước, hash SHA-256,
  ghi atomically (`*.part` → rename), resume có xác minh.
- Clipboard: giới hạn kích thước/MIME; không log nội dung; "privacy pause"; tùy chọn chỉ text.
- Không tự động gửi clipboard lịch sử cũ khi mới kết nối (mặc định: chỉ thay đổi mới).

## 9. Cập nhật & chuỗi cung ứng

- Update metadata: HTTPS; kích thước; SHA-256; **chữ ký** trên manifest (khóa công khai nhúng trong app).
- Từ chối nếu thiếu bất kỳ yếu tố nào; không fallback "chỉ kiểm tra dung lượng".
- **Fork không tự cài binary upstream** đè lên bản của mình.
- Ký số binary: Windows Authenticode, macOS Developer ID + notarization, Linux ký gói/AppImage.
- Khoá ký tách khỏi môi trường build công khai; dùng CI secret an toàn.

## 10. IPC & UI

- Kiểm tra `sender`/`senderFrame` là main frame của tài liệu cục bộ đã đăng ký.
- Chặn `will-navigate`, `will-redirect`, `will-attach-webview`; `setWindowOpenHandler` deny.
- Không `nodeIntegration`; bật `contextIsolation`, `sandbox`.
- Không render HTML từ dữ liệu mạng.

## 11. Firewall & mạng

- Không tự đổi `Public → Private`; không tự xóa block rule.
- Rule mặc định: **Private profile**, **LocalSubnet**, đúng chương trình/port.
- Người dùng có thể chủ động mở rộng; app chỉ hướng dẫn.
- Không mở cổng ra Internet.

## 12. Nhật ký & riêng tư

- Log cục bộ, xoay vòng, mức cấu hình được.
- **Không** ghi: nội dung clipboard, phím, file, khung hình, token, khóa.
- Có thể ghi: sự kiện kết nối/ngắt, thay đổi quyền, lỗi (không nhạy cảm).
- Không telemetry. Không tự gửi log đi đâu.

## 13. Ứng phó sự cố (người dùng)

1. Bấm **ngắt khẩn cấp** hoặc tắt app.
2. Thu hồi thiết bị trong Trust store.
3. Đổi/ghép lại khóa nếu nghi lộ.
4. Kiểm tra Activity để xem phiên bất thường.
5. Cập nhật bản vá; không chạy bản cũ.

## 14. Bảng thay đổi bảo mật

| Ngày | Thay đổi | Lý do | Người |
|---|---|---|---|
| — | Khung ban đầu | — | — |

## 15. Giới hạn đã biết

- LAN không an toàn mặc định; app giảm thiểu nhưng không thay thế được bảo mật vật lý/mạng.
- iOS: điều khiển toàn hệ thống không khả thi; chỉ xem/nhận ở mức cho phép.
- Driver màn hình ảo là bề mặt kernel; cần ký số và kiểm thử kỹ.
- Không chống được kẻ đã kiểm soát hoàn toàn máy đích (admin/root).
