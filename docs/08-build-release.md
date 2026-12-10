# 08 — Build & Release

## 1. Yêu cầu công cụ

| Thành phần | Phiên bản gợi ý |
|---|---|
| Rust | stable mới nhất |
| Node.js | 22+ (24 LTS khuyến nghị) |
| pnpm | 10+ |
| Tauri CLI | v2 |
| FFmpeg (dev) | build hỗ trợ HW encoders |
| Windows | VS Build Tools + Windows SDK |
| macOS | Xcode command line tools |
| Linux | gcc/clang, libwebkit2gtk, pipewire dev |
| Android | Android Studio/SDK + NDK |
| iOS | Xcode + Apple Developer |

## 2. Build cục bộ

```powershell
# Core
cargo build --workspace --release
cargo test --workspace

# UI
pnpm -C app install
pnpm -C app build

# Desktop bundle (ví dụ Windows)
pnpm -C app tauri build
```

Artifact nằm trong `app/src-tauri/target/release/bundle/`.

## 3. CI (GitHub Actions)

- Matrix: `windows-latest`, `macos-latest`, `ubuntu-latest`.
- Bước: checkout → cài Rust/Node/pnpm → cache → `cargo fmt --check` → `clippy` → `test`
  → `pnpm lint/test` → build (chỉ trên nhánh chính/tag).
- Phiên bản pnpm lấy từ `packageManager` trong `app/package.json`; không khai báo thêm `version`
  trong workflow để tránh xung đột.
- Mobile build tách workflow riêng (Android/iOS) để tránh chậm.
- Không đưa secret ký số vào PR từ fork; dùng môi trường bảo vệ.

## 4. Ký số

### Windows
- Authenticode; EV certificate khuyến nghị (SmartScreen).
- Ký `exe`/`msi`/`msix`; timestamp server.
- Driver (IddCx) cần attestation signing + Microsoft submission.

### macOS
- Developer ID Application; `codesign --deep --options runtime`.
- `notarytool` submit + `stapler staple`.
- Hardened runtime + entitlements tối thiểu.

### Linux
- Ký AppImage (gpg) hoặc gói deb/rpm có chữ ký repo.
- Ghi checksum SHA-256 công khai.

### Android
- Keystore riêng; ký APK/AAB; bảo vệ khóa.
- iOS: provisioning profile + ký Apple.

## 5. Manifest cập nhật (ví dụ)

```json
{
  "version": "1.2.3",
  "platform": "windows-x86_64",
  "url": "https://example.invalid/OmniLink-1.2.3.exe",
  "size": 12345678,
  "sha256": "…",
  "signature": "base64(ed25519(sha256(manifest_payload)))",
  "notes_url": "https://example.invalid/notes/1.2.3"
}
```

Quy tắc:
- HTTPS bắt buộc; từ chối redirect sang HTTP.
- Kiểm tra `size` + `sha256` + `signature` trước khi cài.
- Không fallback "chỉ kiểm tra dung lượng".
- **Fork không auto-install binary upstream**; chỉ hiển thị thông báo nếu muốn.

## 6. Phiên bản

- SemVer. `MAJOR` khi phá vỡ protocol; `MINOR` khi thêm tính năng tương thích; `PATCH` khi sửa lỗi.
- Protocol có `version` riêng, độc lập app version nhưng ánh xạ rõ.

## 7. Kênh phát hành

- `dev` (nightly, không ký hoặc ký thử) → `beta` → `stable`.
- Stable phải ký số + qua e2e + security checklist.

## 8. Checklist trước phát hành

- [ ] CI xanh toàn bộ.
- [ ] e2e đạt ngân sách hiệu năng.
- [ ] Security tests xanh.
- [ ] Không TODO bảo mật mở.
- [ ] Binary đã ký + timestamp/notarize.
- [ ] Manifest đúng + chữ ký hợp lệ.
- [ ] Ghi chú phát hành (thay đổi, nâng cấp protocol, hành động người dùng).
- [ ] Rollback: giữ bản trước + hướng dẫn hạ cấp.

## 9. Giấy phép bên thứ ba

- Dùng `cargo-deny`/`cargo-about` và `license-checker` cho JS.
- Ghi danh sách giấy phép vào artifact phát hành.
- Không thêm dependency copyleft mạnh nếu muốn giữ mã riêng (xem `LICENSE-NOTES.md`).

### Phụ thuộc trực tiếp đã kiểm tra ở M0

| Thành phần | Dependency trực tiếp | Giấy phép |
|---|---|---|
| Rust core (`core/crates/*`) | `prost` (`0.13`), `thiserror` (`2`) | `Apache-2.0`, `MIT OR Apache-2.0` |
| Desktop shell (`app/src-tauri`) | `tauri` (`2`), `tauri-build` (`2`), `serde` (`1`), `serde_json` (`1`) | `Apache-2.0 OR MIT`, `MIT OR Apache-2.0` |
| Frontend runtime (`app/`) | `react`, `react-dom`, `@tauri-apps/api` | `MIT`, `Apache-2.0 OR MIT` |
| Frontend tooling (`app/` dev) | `@tauri-apps/cli`, `vite`, `@vitejs/plugin-react`, `typescript`, `vitest`, `@testing-library/*`, `eslint`, `prettier`, `jsdom` | `MIT`, `Apache-2.0`, `Apache-2.0 OR MIT` |
