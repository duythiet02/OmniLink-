# Ghi chú giấy phép & tái sử dụng mã

## Bộ khung này

Các tệp tài liệu/agent/skill trong repo này do bạn tạo cho dự án riêng. Bạn có thể chọn giấy phép cho
phần mã bạn tự viết (ví dụ MIT/Apache-2.0 nếu muốn mở, hoặc giữ riêng tư).

## Nếu tái sử dụng TwinDesk (GPL-3.0)

TwinDesk là **GPL-3.0**. Điều đó có nghĩa:

- **Dùng riêng, không phân phối**: bạn được sửa thoải mái, không bắt buộc công bố.
- **Phân phối** (phát hành bản build, đưa cho người khác, đăng tải):
  - Phải kèm **mã nguồn tương ứng** (bao gồm phần bạn sửa) theo GPL-3.0.
  - Giữ thông báo bản quyền và giấy phép.
  - Ghi rõ các thay đổi so với bản gốc.
  - Không thể áp thêm điều khoản hạn chế trái GPL lên người nhận.
- **Suy luận**: nếu bạn "dựa vào" TwinDesk để viết lại gần như toàn bộ, rất có thể đây là **tác phẩm phái sinh**
  → phải GPL-3.0. Nếu bạn chỉ tham khảo ý tưởng và viết lại độc lập (clean-room), có thể giữ giấy phép riêng,
  nhưng ranh giới này mong manh — nên tham vấn ý kiến pháp lý nếu định phân phối.

### Cách an toàn để "dựa vào" mà không vướng giấy phép

1. **Chỉ tham khảo hành vi/tài liệu**, không copy mã.
2. Viết lại từ đầu theo thiết kế của bạn (repo này).
3. Nếu copy một đoạn nhỏ, ghi rõ nguồn + giấy phép + giữ GPL cho toàn bộ dự án.
4. **Không trộn** mã GPL-3.0 với mã GPL-2.0 (Deskflow) trong cùng sản phẩm nếu chưa kiểm tra tương thích.

> Đây là hướng dẫn kỹ thuật, không phải tư vấn pháp lý.

## Thư viện bên thứ ba

Trước khi thêm dependency:

- Kiểm tra giấy phép tương thích với giấy phép bạn chọn cho OmniLink.
- Ghi vào `docs/08-build-release.md` mục "Third-party licenses" hoặc dùng công cụ như `cargo-deny`,
  `cargo-about`, `license-checker`.
- Tránh thư viện copyleft mạnh (GPL/AGPL) nếu bạn muốn giữ OmniLink riêng tư/khép kín.

## Nhãn hiệu

Không dùng tên/logo của TwinDesk, Deskflow, KDE, Microsoft, Apple trong sản phẩm của bạn theo cách gây
nhầm lẫn về nguồn gốc. "OmniLink" là **tên tạm**; kiểm tra nhãn hiệu trước khi phát hành công khai.
