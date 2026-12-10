# 09 — Worklog (bộ nhớ giữa các phiên)

> Antigravity mỗi phiên bắt đầu với ngữ cảnh mới. File này là **bộ nhớ dài hạn** của dự án:
> đã làm gì, test nào đã chạy, quyết định nào đã chốt, còn kẹt gì.
>
> Quy ước: mục **mới nhất ở trên cùng**; chỉ thêm, không sửa lịch sử (trừ khi sửa lỗi chính tả).
> Không ghi secret, nội dung clipboard, khoá, token hay dữ liệu người dùng.

## Cách dùng

- **Đầu phiên**: đọc mục mới nhất + `KICKOFF.md` §4 (milestone hiện tại).
- **Cuối phiên**: thêm một mục theo mẫu dưới, kể cả khi chưa xong (ghi rõ blocker).
- **Khi context dài**: tóm tắt vào worklog rồi mở phiên mới.

## Mẫu mục

```markdown
## YYYY-MM-DD — Mx <tên ngắn> — DONE | WIP | BLOCKED

- **Mục tiêu phiên**: ...
- **Đã làm**: ...
- **Tệp chính**: `path` — ...
- **Kiểm thử**: `lệnh` → pass/fail (dán số liệu nếu có)
- **Quyết định/ADR**: ...
- **Rủi ro/blocker**: ...
- **Bước tiếp theo**: ...
- **Commit**: `type: mô tả` (nếu có)
```

## Checklist đầu phiên

- [ ] Đọc `AGENTS.md` + `KICKOFF.md` §4.
- [ ] Đọc mục worklog mới nhất.
- [ ] Xác nhận milestone hiện tại và **không** vượt milestone.
- [ ] Chạy `scripts/prereqs.ps1 -Strict` (nếu máy mới/đổi toolchain).
- [ ] Chạy `scripts/check.ps1 -Strict` để biết trạng thái đầu vào.

## Checklist cuối phiên

- [ ] Gate `scripts/check.ps1 -Strict` xanh (hoặc ghi rõ lý do đỏ).
- [ ] Cập nhật tài liệu/ADR liên quan.
- [ ] Thêm mục worklog.
- [ ] Đề xuất commit message; không tự push nếu chưa được phép.
- [ ] Nêu rõ bước tiếp theo và điều kiện dừng.

---

## 2026-12-11 — M0 Nền móng — DONE

- **Mục tiêu phiên**: Hoàn thiện Milestone M0 (nền móng monorepo Rust + Tauri v2 + CI + gate `-Strict`), không sang M1.
- **Đã làm**:
  - Cài đặt công cụ M0 (`Git 2.56.1`, `Rust 1.100.1` + `rustfmt`/`clippy`, `pnpm 10.34.9`), xác nhận `scripts/prereqs.ps1 -Strict` đủ, khởi tạo `git init -b main`.
  - Tạo `rust-toolchain.toml` và `Cargo.toml` workspace (`unsafe_code = "forbid"`, `exclude = ["app/src-tauri"]`).
  - Ủy quyền `protocol-engineer` tạo đủ 6 crate trong `core/crates/`: `omnilink-proto` (khung `ver(1)|type(1)|len(u32 BE)|payload`, `MAX_CONTROL_FRAME = 1 MiB`, `Hello`/`PermissionState`/`PermissionRequest`/`PermissionRevoke`, 11 test), 4 crate stub (`omnilink-transport`, `omnilink-discovery`, `omnilink-pairing`, `omnilink-session`), và `omnilink-daemon` in `omnilink-daemon 0.1.0` + 1 test.
  - Dựng `app/` (Tauri v2 + React 19 + TS 6 + Vite 8 + Vitest 5 + ESLint 10 + Prettier 3): i18n `vi`/`en`, 1 test UI, vỏ `app/src-tauri` (`OmniLink`, `com.omnilink.app`, 1000×700, tray có menu `Quit`, chặn `on_navigation`/`on_new_window`, `withGlobalTauri: false`, 3 test Rust, bộ icon chuẩn).
  - Cập nhật `.github/workflows/ci.yml` (`package_json_file: app/package.json`, `run_install: false`, cài phụ thuộc WebKit trên Ubuntu, kiểm tra Tauri) và bảng giấy phép trực tiếp M0 trong `docs/08-build-release.md` (không có dependency GPL/AGPL).
- **Tệp chính**: `rust-toolchain.toml`, `Cargo.toml`, `Cargo.lock`, `core/crates/*`, `app/*`, `app/src-tauri/*`, `.github/workflows/ci.yml`, `docs/08-build-release.md`.
- **Kiểm thử**:
  - `scripts/prereqs.ps1 -Strict` → pass (exit 0)
  - `cargo fmt --all -- --check` & `cargo clippy --workspace --all-targets -- -D warnings` → pass
  - `cargo test --workspace` → pass (`omnilink-proto`: 11 passed; `omnilink-daemon`: 1 passed; 0 failed)
  - `cargo run -p omnilink-daemon` → `omnilink-daemon 0.1.0`
  - `pnpm -C app lint` / `test` / `build` → pass (`1 passed` Vitest; Vite build sạch)
  - `cargo fmt/clippy/test/build --manifest-path app/src-tauri/Cargo.toml` → pass (`3 passed`)
  - Smoke launch `app/src-tauri/target/debug/omnilink-app.exe` → mở cửa sổ tiêu đề `OmniLink`, dọn sạch tiến trình (`0` sót lại)
  - `scripts/check.ps1 -Strict` → pass (`Checks run: 7`, `Checks failed: 0`)
- **Quyết định/ADR**: Giữ nguyên ADR 0001–0003; dùng `exclude = ["app/src-tauri"]` ở root `Cargo.toml` để tách workspace `core/` khỏi phụ thuộc WebKit; cấu hình `package_json_file: app/package.json` cho `pnpm/action-setup@v4`.
- **Rủi ro/blocker**: CI trên GitHub chưa chạy thực tế cho đến khi người dùng commit và push; fuzz target `cargo-fuzz` riêng cho `omnilink-proto` cần thêm trước/trong M1 (đã có deterministic corpus test 1.536 mẫu trong `cargo test`); nếu chạy lệnh trong cửa sổ terminal mở trước đó cần mở terminal mới để nhận `PATH`.
- **Bước tiếp theo**: Chờ người dùng xác nhận M0, commit/push để kiểm tra CI xanh trên 3 OS, rồi mới bắt đầu phiên M1.
- **Commit**: Chưa commit (đề xuất Conventional Commits trong báo cáo).

## 2026-12-10 — Scaffold Antigravity — DONE

- **Mục tiêu phiên**: chuẩn hóa repo theo Google Antigravity để agent triển khai M0–M6.
- **Đã làm**:
  - Chuyển cấu hình sang `AGENTS.md` + `.agents/{rules,skills,agents}`.
  - Thêm 7 rule, 10 skill, 3 subagent; validator `scripts/check-agent-config.mjs`.
  - Thêm `KICKOFF.md` (runbook), `scripts/prereqs.ps1`, `.gitattributes`.
  - Siết `scripts/check.ps1` với `-Strict`.
- **Tệp chính**: `KICKOFF.md`, `AGENTS.md`, `README.md`, `PROMPT.md`,
  `.agents/rules/delivery-process.md`, `scripts/prereqs.ps1`, `scripts/check.ps1`.
- **Kiểm thử**: `node scripts/check-agent-config.mjs` → ok; `scripts/check.ps1` → pass
  (Rust/JS bỏ qua vì chưa cài toolchain).
- **Quyết định/ADR**: giữ tên tạm OmniLink; stack theo ADR 0001–0002.
- **Rủi ro/blocker**: máy dev chưa có `cargo`/`pnpm`; chưa `git init`; chưa có mã nguồn.
- **Bước tiếp theo**: cài toolchain (KICKOFF §1.3), `git init`, chạy phiên M0.
- **Commit**: chưa có (repo chưa khởi tạo).
