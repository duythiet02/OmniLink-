# 07 — Testing & Performance

## 1. Kim tự tháp kiểm thử

```text
        e2e (ít, chậm)         2 máy thật / VM trong LAN
      integration (vừa)        loopback peer, transport thật
    unit + fuzz (nhiều)        protocol, permission, codec helpers
```

## 2. Unit

- **Protocol**: encode/decode round-trip; biên (len=0, len=max, ver sai, type lạ).
- **Permission engine**: bảng chuyển trạng thái (mọi cặp feature × direction × actor).
- **Pairing**: SAS khớp/không khớp; token hết hạn; rate-limit.
- **File**: path traversal, symlink, hash sai, resume offset, giới hạn kích thước.
- **Settings**: `normalize()` không bao giờ tạo giá trị nguy hiểm.

## 3. Fuzz

- Mỗi decoder công khai có fuzz target (`cargo-fuzz`): không panic, không đọc ngoài biên.
- Fuzz tối thiểu trong CI nightly; chạy cục bộ trước khi phát hành.

## 4. Integration

- Dựng **peer loopback** trong test: cùng process, transport thật trên `127.0.0.1`, cert tạm.
- Kịch bản:
  - Ghép đôi thành công/thất bại.
  - Kết nối lại sau mất mạng giả lập (đóng socket).
  - Grant từ peer bị từ chối; revoke được chấp nhận.
  - Gửi file lớn có resume.
  - Clipboard đúng quyền.

## 5. E2E

- Hai máy (hoặc VM) trong LAN thật; script điều khiển.
- Đo:
  - Input latency (p50/p95/p99).
  - Glass-to-glass video latency.
  - Băng thông file.
  - Thời gian kết nối lại.
- Chạy trước mỗi bản phát hành; ghi kết quả vào `docs/` hoặc CI artifact.

## 6. Kiểm thử bảo mật

- **MITM**: chèn cert lạ → phải từ chối.
- **Downgrade**: ép phiên bản/ALPN cũ → phải từ chối.
- **Peer grant**: gửi `PermissionState(true)` → bị loại bỏ.
- **IPC**: gọi từ frame lạ / webview → bị từ chối.
- **Update**: thiếu digest / digest sai / HTTP → từ chối.
- **Path traversal**: tên file `../` → bị chặn.
- **Rate limit**: brute-force pairing → bị khóa tạm.

## 7. Ngân sách hiệu năng

| Chỉ số | Mục tiêu | Đo ở |
|---|---|---|
| Input thêm (LAN dây) | p95 < 15 ms | e2e |
| Chuyển máy bằng mép | < 100 ms | e2e |
| Video 1080p60 | p95 < 50 ms | e2e |
| Video 4K60 | tương tác < 80 ms | e2e |
| Kết nối lại | < 3 s | integration |
| Bộ nhớ (8h) | tăng < 50 MB | soak |
| CPU khi idle | < 1% | e2e |

Vượt ngân sách > 10% mà không có ADR giải thích → không merge.

## 8. Soak & stress

- Chạy 8 giờ với input/video/clipboard liên tục; kiểm tra rò rỉ bộ nhớ/handle.
- Mạng chập chờn (mất gói 5–10%, jitter cao) → app phải phục hồi.
- Nhiều thiết bị (≥4) → giới hạn tài nguyên hợp lý.

## 9. Quy ước test

- Tên test mô tả hành vi: `peer_cannot_grant_input_permission`.
- Mỗi bug sửa xong phải có test tái hiện.
- Không `#[ignore]`/`skip` nếu không có issue + lý do.
- Test không phụ thuộc thời gian thực nếu có thể (dùng clock injectable).

## 10. Lệnh

```powershell
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all -- --check
pnpm -C app test
pnpm -C app lint
powershell -ExecutionPolicy Bypass -File scripts/check.ps1
```
