# Tài liệu OmniLink

Thi công theo [`../KICKOFF.md`](../KICKOFF.md); nhật ký phiên ở [`09-worklog.md`](09-worklog.md).

Thứ tự đọc đề xuất:

1. [00-charter.md](00-charter.md) — vì sao, phạm vi, tiêu chí thành công.
2. [01-architecture.md](01-architecture.md) — thành phần và ranh giới tin cậy.
3. [02-protocol.md](02-protocol.md) — discovery, ghép đôi, transport, kênh.
4. [03-security.md](03-security.md) — mô hình mối đe dọa và bất biến.
5. [04-feature-matrix.md](04-feature-matrix.md) — nền tảng nào làm được gì.
6. [05-roadmap.md](05-roadmap.md) — mốc M0–M6.
7. [06-platform-notes.md](06-platform-notes.md) — cạm bẫy từng OS.
8. [07-testing.md](07-testing.md) — test & ngân sách hiệu năng.
9. [08-build-release.md](08-build-release.md) — build, ký, phát hành, cập nhật.
10. [09-worklog.md](09-worklog.md) — nhật ký phiên (bộ nhớ dài hạn).
11. [glossary.md](glossary.md) — thuật ngữ.

Quyết định kiến trúc: [`adr/`](adr/).

## Quy ước tài liệu

- Tiếng Việt cho tài liệu thiết kế; thuật ngữ kỹ thuật giữ tiếng Anh.
- Mọi thay đổi hành vi bảo mật phải cập nhật `03-security.md` mục 14.
- Quyết định kiến trúc mới → thêm ADR, không sửa lịch sử ADR cũ (đánh dấu "Superseded").
