# ADR 0003 — Chiến lược giấy phép & tái sử dụng

- **Trạng thái**: Accepted
- **Ngày**: 2026-12-10
- **Người quyết định**: chủ dự án

## Bối cảnh

Dự án lấy cảm hứng từ TwinDesk (GPL-3.0). Chủ dự án muốn một app riêng, có thể không phân phối
công khai. Cần tránh vướng giấy phép nếu sau này muốn giữ mã riêng hoặc phân phối.

## Quyết định

- **Viết lại độc lập (clean-room)** theo thiết kế trong repo này; **không copy mã** từ TwinDesk hay
  dự án GPL khác.
- Chỉ dùng hành vi/tài liệu công khai làm tham khảo.
- Nếu buộc phải dùng một đoạn mã GPL: toàn bộ dự án chuyển GPL-3.0 tương thích, ghi nguồn rõ ràng.
- Không trộn GPL-2.0 (Deskflow) với GPL-3.0 trong cùng sản phẩm khi chưa kiểm tra.
- Dependency: ưu tiên MIT/Apache/BSD; tránh AGPL/GPL mạnh nếu muốn giữ riêng.

## Các lựa chọn đã cân nhắc

| Lựa chọn | Ưu | Nhược |
|---|---|---|
| Clean-room, giấy phép riêng (chọn) | Tự do phân phối/giữ kín | Tốn công viết lại |
| Fork TwinDesk GPL-3.0 | Nhanh có tính năng | Phải GPL khi phân phối |
| Trộn nhiều nguồn | Tái dùng tối đa | Rủi ro pháp lý cao |

## Hệ quả

- Tích cực: kiểm soát giấy phép, kiến trúc sạch.
- Tiêu cực: không tái dùng trực tiếp mã có sẵn; cần tự viết nhiều.
- Tuân thủ: ghi nguồn mọi dependency; dùng `cargo-deny`.

> Không phải tư vấn pháp lý. Tham vấn luật sư nếu phân phối thương mại.
