# 00 — Project Charter

## 1. Tầm nhìn

Một ứng dụng **riêng tư, offline, chạy trong LAN** cho phép một người dùng điều khiển và chia sẻ giữa
**tất cả thiết bị của mình** (Windows, macOS, Linux, Android, iOS) với trải nghiệm liền mạch:

> Đưa con trỏ sang mép màn hình → điều khiển máy bên cạnh. Kéo cửa sổ sang → dùng máy kia làm màn hình phụ.
> Copy ở máy này → paste ở máy kia. Kéo file → file sang máy kia.

Không tài khoản. Không cloud. Không Internet. Chỉ mạng LAN và sự tin cậy giữa các thiết bị của chính bạn.

## 2. Người dùng & tình huống

- **Persona duy nhất**: chủ sở hữu nhiều thiết bị, muốn một "không gian làm việc" thống nhất.
- Tình huống chính:
  1. PC Windows + laptop Windows đặt cạnh nhau → dùng chung chuột/phím, kéo file, chuyển clipboard.
  2. Laptop làm màn hình phụ cho PC (extend) khi đi công tác, không có Internet.
  3. Điện thoại Android điều khiển nhẹ / gửi file / xem màn hình.
  4. Mac/iPhone tham gia ở mức hệ điều hành cho phép (xem ma trận tính năng).

## 3. Phạm vi (in scope)

- Discovery trong LAN (mDNS) + nhập IP thủ công.
- Ghép đôi có xác nhận hai chiều, lưu tin cậy, thu hồi thiết bị.
- Transport mã hóa, xác thực, chống downgrade.
- KVM: chuột/bàn phím, edge switching, hotkey, ngắt khẩn cấp.
- Màn hình: xem/điều khiển từ xa; màn hình phụ (virtual display).
- Clipboard, file/thư mục, âm thanh, thông báo.
- Android: gửi màn hình, điều khiển, file. iOS: xem/nhận ở mức cho phép.
- Cập nhật có xác minh chữ ký/digest (không bắt buộc online).

## 4. Phi mục tiêu (out of scope) — giai đoạn đầu

- Chạy qua Internet / NAT traversal / relay công cộng (có thể thêm sau, nhưng không phải P0).
- Tài khoản đám mây, đồng bộ đa người dùng, chia sẻ cho người ngoài.
- Di chuyển tiến trình đang chạy (process migration) giữa các OS.
- Điều khiển toàn hệ thống trên iOS (hệ điều hành không cho phép).
- Tự động cài driver/service mà không có sự đồng ý rõ ràng.
- Hỗ trợ mọi biến thể Linux ngay từ đầu (ưu tiên Wayland phổ biến + X11).

## 5. Tiêu chí thành công (đo được)

| Lĩnh vực | Mục tiêu |
|---|---|
| KVM LAN (Ethernet/Wi-Fi 6) | Độ trễ input bổ sung < 15 ms (p95), không rớt phím |
| Chuyển máy bằng mép | < 100 ms từ lúc chạm mép đến khi máy kia nhận điều khiển |
| Màn hình 1080p60 LAN | < 50 ms glass-to-glass (p95), < 2% packet loss chịu được nhờ FEC |
| Màn hình 4K60 LAN | Giảm chất lượng linh hoạt, giữ tương tác < 80 ms |
| File | > 80% băng thông LAN khả dụng; resume sau mất mạng |
| Bảo mật | 0 quyền tự cấp từ xa; 100% đường dẫn quyền đi qua permission engine |
| Ổn định | Chạy 8 giờ không rò rỉ bộ nhớ; tự phục hồi sau mất mạng |
| Trải nghiệm | Ghép đôi < 30 giây; kết nối lại < 3 giây |

## 6. Ràng buộc

- **Một người dùng**, nhưng vẫn phải chịu được kịch bản "máy bị chiếm" → phòng thủ theo chiều sâu.
- **Không có backend**. Mọi logic ở client; discovery + transport trực tiếp.
- **Đa nền tảng** với khả năng hệ điều hành rất khác nhau → ma trận tính năng phải trung thực.
- **Phần cứng người dùng không xác định** → cần fallback phần mềm khi không có GPU encoder.
- **Giấy phép**: xem `LICENSE-NOTES.md`.

## 7. Rủi ro chính & giảm thiểu

| Rủi ro | Mức | Giảm thiểu |
|---|---|---|
| Virtual display driver phức tạp/ký số | Cao | Làm ở M5; bản đầu dùng "remote view" thay vì extend |
| Input injection cần quyền cao | Cao | Helper riêng, cài có đồng ý, chạy tối thiểu quyền |
| Khác biệt capture/encode mỗi OS | Cao | Trừu tượng hóa `Capturer`/`Encoder`; test theo OS |
| iOS hạn chế | Trung bình | Định vị iOS là viewer/receiver rõ ràng |
| Độ trễ video | Trung bình | Hardware encode, FEC, adaptive bitrate, đo liên tục |
| Rò rỉ bảo mật qua quyền | Cao | Mặc định đóng, permission engine tập trung, test bắt buộc |
| Bảo trì lâu dài | Trung bình | Monorepo, CI, ADR, test, tài liệu |

## 8. Nguyên tắc ra quyết định

Khi xung đột: **An toàn > Ổn định > Hiệu năng > Tính năng**. Quyết định kiến trúc ghi thành ADR.
