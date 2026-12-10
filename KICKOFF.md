# KICKOFF — Thi công OmniLink bằng Google Antigravity

> Đây là **runbook thi công**. Antigravity tự đọc `AGENTS.md` + `.agents/`; file này nói **bạn và agent
> làm gì, theo thứ tự nào, và dừng ở đâu**. Đọc mục 1–4 trước phiên đầu tiên.
>
> Ứng dụng chạy **offline/LAN**, nhưng **quá trình phát triển** vẫn cần Internet để tải crate/npm và
> để Antigravity hoạt động (agent là dịch vụ cloud). Đừng nhầm hai thứ này.

---

## 0. Đã chuẩn bị sẵn trong repo

| Hạng mục | Trạng thái | Ghi chú |
|---|---|---|
| Tài liệu thiết kế `docs/00–08` | ✅ | Tiếng Việt, đủ để triển khai |
| ADR 0001–0003 | ✅ | Stack, transport/bảo mật, giấy phép |
| `AGENTS.md` | ✅ | Luật always-on |
| `.agents/rules/` (7) | ✅ | `always_on`, `model_decision`, `glob` |
| `.agents/skills/` (10) | ✅ | Quy trình theo tính năng |
| `.agents/agents/` (3) | ✅ | `protocol-engineer`, `security-auditor`, `platform-engineer` |
| CI skeleton | ✅ | Chờ `Cargo.toml` / `app/package.json` để chạy |
| `scripts/check.ps1` | ✅ | Thêm `-Strict` cho cổng nghiệm thu |
| `scripts/prereqs.ps1` | ✅ | Kiểm tra công cụ, **không tự cài** |
| `docs/09-worklog.md` | ✅ | Bộ nhớ giữa các phiên |
| **Mã nguồn (M0)** | ❌ | Antigravity tạo theo mục 4.1 |
| **Git repo** | ❌ | `git init` ở bước 1.5 |

---

## 1. Điều kiện tiên quyết

### 1.1 Kiểm tra nhanh

```powershell
powershell -ExecutionPolicy Bypass -File scripts/prereqs.ps1 -Strict
```

Lệnh này **chỉ kiểm tra**, không cài gì. Nếu thiếu, xem bảng dưới.

### 1.2 Bảng công cụ

| Công cụ | Cần cho | Bắt buộc ở |
|---|---|---|
| Git | Repo, commit, Antigravity nhận diện repo root | M0 |
| Rust (rustup: `rustc`, `cargo`, `rustfmt`, `clippy`) | Toàn bộ core | M0 |
| Visual Studio Build Tools 2022 (C++ + Windows SDK) | Link Rust trên Windows | M0 |
| WebView2 Runtime | Tauri trên Windows (Win11 thường có sẵn) | M0 |
| Node.js 24 LTS (22+) | UI React/TS | M0 |
| pnpm 10 (`npm i -g pnpm@10`) | UI | M0 |
| Tauri CLI v2 (devDependency, không cần global) | `pnpm tauri` | M0 |
| FFmpeg (dev) | Hardware encode | M4 |
| Android Studio + JDK 17 + SDK/NDK | Android | M6 |
| Xcode + Command Line Tools | macOS/iOS | M4/M6 |

### 1.3 Cài trên Windows (PowerShell)

> Chạy từng lệnh, đọc kết quả. VS Build Tools sẽ hỏi UAC — **đây là thay đổi hệ thống do bạn chủ động
> thực hiện**, không phải agent tự làm.

```powershell
winget install --id Git.Git -e
winget install --id Rustlang.Rustup -e
winget install --id Microsoft.VisualStudio.2022.BuildTools -e --override "--wait --passive --add Microsoft.VisualStudio.Workload.VCTools --add Microsoft.VisualStudio.Component.Windows11SDK.22621"
winget install --id OpenJS.NodeJS.LTS -e
winget install --id Microsoft.EdgeWebView2Runtime -e
```

Sau khi cài Node:

```powershell
npm install -g pnpm@10
```

Tauri CLI: **không cài global**. Ở M0, thêm `@tauri-apps/cli` vào `app/devDependencies` rồi dùng
`pnpm -C app tauri ...`.

### 1.4 macOS / Linux

- macOS: `xcode-select --install`; Rust qua [rustup.rs](https://rustup.rs); Node qua `nvm`/`brew`;
  `npm install -g pnpm@10`.
- Linux (Debian/Ubuntu): `sudo apt install build-essential pkg-config libssl-dev libwebkit2gtk-4.1-dev libayatana-appindicator3-dev librsvg2-dev`; Rust qua rustup; Node qua `nvm`; `npm install -g pnpm@10`.
- Linux (M4+): thêm gói phát triển PipeWire/portal.

### 1.5 Sau khi cài

1. **Mở terminal mới** (PATH mới có hiệu lực).
2. Chạy lại `scripts/prereqs.ps1 -Strict` → phải báo đủ.
3. Khởi tạo repo (một lần):

```powershell
git init -b main
git add .
git commit -m "chore: scaffold OmniLink with Antigravity config"
```

---

## 2. Mở dự án trong Antigravity

1. **Open Folder** trỏ đúng `...\Documents\Default Project\OmniLink` — **không mở thư mục cha**.
   Rules/skills chỉ được quét từ workspace tới repo root.
2. Vào **Customizations → Installed → Skills & Rules**, xác nhận thấy:
   - 7 rules, 10 skills, 3 agents.
   - Nếu thiếu: chạy `node scripts/check-agent-config.mjs` và xem mục 9.
3. Thiết lập khuyến nghị:
   - **Terminal**: sandbox; cho phép các tiền tố `cargo`, `pnpm`, `node`, `git`,
     `powershell -ExecutionPolicy Bypass -File scripts/`.
   - **File access**: chỉ trong workspace. Không cấp quyền ghi ra ngoài trừ khi bạn chủ động.
   - **Network**: agent cần Internet; sản phẩm thì không.
4. Chọn model:
   - Kiến trúc/bảo mật (M0, M1, M4): model mạnh nhất.
   - Việc lặp lại (UI, test, docs): model nhanh/tiết kiệm.
   - Subagent đã khai báo `model: inherit`; có thể đổi sang `pro` cho `security-auditor`.
5. Không dán secret/thông tin cá nhân vào chat. Dùng placeholder.

---

## 3. Giao thức phiên làm việc (bắt buộc)

**Một milestone cho một phiên.** Không trộn M1 với M2.

Vòng lặp chuẩn:

1. **Đọc**: `AGENTS.md`, `KICKOFF.md` §4 (milestone hiện tại), `docs/09-worklog.md` (phiên trước),
   skill liên quan.
2. **Lập kế hoạch**: gõ `/plan`, để agent tạo kế hoạch; **bạn duyệt** trước khi sửa tệp.
3. **Triển khai nhỏ**: từng thay đổi có thể review; rủi ro thì sau feature flag.
4. **Kiểm thử**: chạy đúng lệnh ở "Cổng nghiệm thu" của milestone.
5. **Tự kiểm bảo mật**: đối chiếu `.agents/rules/security-invariants.md`.
6. **Cập nhật tài liệu**: protocol/permissions/platform notes + ADR nếu đổi kiến trúc.
7. **Báo cáo + worklog + commit**: theo mục 6.
8. **Dừng**: chờ bạn xác nhận trước milestone kế.

### Subagent dùng khi nào

| Subagent | Dùng cho | Không dùng cho |
|---|---|---|
| `protocol-engineer` | `core/`: framing, discovery, pairing, transport, permission engine | UI, driver, mobile |
| `platform-engineer` | `helper/`, `display/`, `mobile/`: capture/inject/virtual display | protocol thuần |
| `security-auditor` | Review đọc-only sau thay đổi rủi ro (M1, M3, M4, M6) | Viết code |

Có thể chạy song song các crate độc lập, nhưng **một người chịu trách nhiệm tích hợp** (agent chính)
và phải tự chạy lại toàn bộ test sau khi merge.

### Quản lý ngữ cảnh

- Phiên dài → `/compact` hoặc mở phiên mới; **luôn** đọc `docs/09-worklog.md` trước.
- Không để agent "nhớ miệng": quyết định phải nằm trong ADR/worklog/docs.
- Nếu agent mâu thuẫn với tài liệu → dừng, hỏi, cập nhật tài liệu trước.

### Cổng nghiệm thu (gate)

Trước khi báo "xong" bất kỳ milestone nào:

```powershell
powershell -ExecutionPolicy Bypass -File scripts/check.ps1 -Strict
```

`-Strict` **fail nếu thiếu toolchain, thiếu `Cargo.toml`/`app/package.json`, hoặc test/lint lỗi**.
Không chấp nhận "chạy được trên máy tôi" mà bỏ qua gate.

---

## 4. Kế hoạch thi công chi tiết

> Nguồn sự thật: `docs/05-roadmap.md` (mục tiêu/exit) + mục này (việc cụ thể). Nếu lệch, roadmap thắng.

### 4.1 M0 — Nền móng

**Mục tiêu**: repo build/test được, CI xanh, app khung mở được. **Không** làm tính năng.

Việc cần làm:

- [ ] `rust-toolchain.toml`: channel `stable`, components `rustfmt`, `clippy`.
- [ ] `Cargo.toml` workspace, members đúng `bootstrap-monorepo`; `[workspace.lints.rust] unsafe_code = "forbid"`.
- [ ] Tạo đủ 6 crate trong `core/crates/` (stub biên dịch được):
  - `omnilink-proto` (đầy đủ), `omnilink-transport`, `omnilink-discovery`, `omnilink-pairing`,
    `omnilink-session` (lib rỗng có `//!`), `omnilink-daemon` (bin in tên + version).
- [ ] `omnilink-proto`:
  - `FrameType` (`Control=1, Input=2, Video=3, File=4, Clipboard=5, Audio=6, Bulk=7`).
  - `Frame { ver, kind, payload }` encode/decode: `ver(1) | type(1) | len(u32 BE) | payload`.
  - `MAX_CONTROL_FRAME = 1 MiB`; lỗi typed (`thiserror`): `BadVersion`, `BadType`, `TooLarge`, `Truncated`.
  - Message `Hello`, `PermissionState`, `PermissionRequest`, `PermissionRevoke` bằng `prost` derive
    (không cần `protoc`).
  - Test: round-trip; `ver` sai; `type` lạ; `len` > max; payload cụt; `len = 0`.
- [ ] `app/`: Tauri v2 + React + TS + Vite.
  - `package.json` có `"packageManager": "pnpm@10.x"` (CI đọc trường này; **không** khai báo
    `version` riêng trong workflow để tránh xung đột).
  - `pnpm` scripts: `dev`, `build`, `lint`, `test`, `tauri`.
  - `@tauri-apps/cli` trong devDependencies; ESLint + Prettier + Vitest; 1 test render tiêu đề.
  - Tauri: productName `OmniLink`, identifier `com.omnilink.app`, cửa sổ 1000×700, tray có menu Quit.
  - Không `nodeIntegration`; bật `contextIsolation` + `sandbox`.
- [ ] `scripts/check.ps1 -Strict` chạy được; `node scripts/check-agent-config.mjs` xanh.
- [ ] `.github/workflows/ci.yml`: thêm job `config` và bước `pnpm -C app build`.
- [ ] Rà ADR 0001–0003; thêm ADR nếu có quyết định mới.
- [ ] `.gitattributes` (LF cho text, CRLF cho `.ps1`) — đã có sẵn.

**Skill**: `/bootstrap-monorepo`.

**Cổng nghiệm thu**:

```powershell
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
pnpm -C app install
pnpm -C app lint
pnpm -C app test
pnpm -C app build
powershell -ExecutionPolicy Bypass -File scripts/check.ps1 -Strict
```

**Exit**: tất cả xanh; `pnpm -C app tauri dev` mở cửa sổ "OmniLink"; CI xanh sau khi push.

**Dừng & hỏi**: nếu cần cài global tool, đổi identifier, hoặc thêm dependency copyleft mạnh.

---

### 4.2 M1 — Kết nối tin cậy

**Mục tiêu**: hai máy tìm thấy nhau, ghép đôi có xác nhận, kết nối mã hóa + ghim, permission engine.

- [ ] `omnilink-discovery`: mDNS `_omnilink._udp.local` (`mdns-sd`), TXT đúng `docs/02-protocol.md`;
      nhập `host[:port]`; rate-limit; test parse TXT + từ chối gói sai.
- [ ] `omnilink-transport`: QUIC `quinn` + `rustls`; cert tự ký (`rcgen`) lưu theo OS; ALPN `omnilink/1`;
      verifier ghim SHA-256; test loopback 2 endpoint + test cert lạ bị chặn + test downgrade ALPN.
- [ ] `omnilink-pairing`: SPAKE2 (`spake2`), SAS 6 số; QR one-time (`qrcode`) hết hạn ≤120s;
      rate-limit; trust store (`keyring` cho secret + JSON metadata).
- [ ] `omnilink-session`: state machine `IDLE→…→READY→…`; permission engine đủ 12 feature × 2 hướng.
- [ ] `omnilink-daemon`: IPC named pipe/UDS + token mỗi lần chạy; kiểm tra sender; command typed.
- [ ] UI: danh sách thiết bị, hộp thoại ghép đôi (SAS/QR), bật/tắt quyền, Activity, nút thu hồi.
- [ ] Test bảo mật: peer gửi `PermissionState(true)` bị loại; peer revoke được nhận; MITM bị chặn;
      reconnect tắt `input`/`screen_*` theo mặc định.

**Skill**: `/discovery-and-pairing`, `/lan-transport-security`, `/permissions-and-consent`.
**Subagent**: `protocol-engineer`; sau đó `security-auditor`.

**Exit**: ghép 2 máy thật < 30s; kết nối lại < 3s; toàn bộ test bảo mật xanh.

**Dừng & hỏi**: nếu cần mở firewall, đổi network profile, hoặc chọn cách lưu khóa ngoài keychain.

---

### 4.3 M2 — Clipboard + File

- [ ] Kênh `clipboard` (`arboard`): text + ảnh có giới hạn; MIME; "privacy pause"; không log nội dung.
- [ ] Kênh `file`: offer/accept/deny; chunk 1 MiB; SHA-256; resume theo offset; ghi `.part` rồi rename;
      chặn `..`, symlink, tên tuyệt đối; kiểm tra dung lượng đích.
- [ ] UI: kéo–thả, tiến trình, hủy, lịch sử nhận, mở thư mục.
- [ ] Test: traversal, symlink, hash sai, resume, quyền tắt → từ chối.

**Skill**: `/file-and-clipboard`.

**Exit**: gửi 5 GB có resume khi rút mạng; clipboard 2 chiều đúng quyền.

**Dừng & hỏi**: nếu muốn tự động nhận file vào thư mục mặc định (mặc định: luôn hỏi).

---

### 4.4 M3 — KVM (giá trị cốt lõi)

- [ ] Capture input cục bộ (Windows/macOS/Linux) + chuẩn hóa **scancode**; gộp mouse move 4–8ms.
- [ ] Helper inject: Windows `SendInput` (`windows` crate), macOS `CGEvent`, Linux `uinput`/`evdev`.
      Helper chỉ nhận IPC đã xác thực; chỉ inject khi `READY` + quyền `input`.
- [ ] Bố cục nhiều màn hình/nhiều máy; edge switching; hotkey đổi máy.
- [ ] **Ngắt khẩn cấp** toàn cục (hotkey đăng ký ở daemon/helper), hoạt động cả khi UI treo.
- [ ] Chỉ báo "đang điều khiển / đang bị điều khiển" + tray.
- [ ] Test: không rớt phím; chuyển máy < 100ms; emergency luôn dừng.

**Skill**: `/input-sharing-kvm`, `/permissions-and-consent`.
**Subagent**: `platform-engineer` (Windows trước), `protocol-engineer` (kênh input).

**Exit**: dùng thật 2 máy Windows cạnh nhau 1 ngày; input p95 < 15ms.

**Dừng & hỏi**: nếu cần driver Interception hoặc quyền admin cho helper.

---

### 4.5 M4 — Màn hình: xem & điều khiển

- [ ] Capture: Windows WGC/DDA; macOS ScreenCaptureKit; Linux PipeWire/portal (fallback X11).
- [ ] Encode: `ffmpeg-next` + HW (NVENC/AMF/QSV/VideoToolbox/VAAPI), fallback x264.
- [ ] Packetize: keyframe qua stream, P-frame qua datagram; FEC; adaptive bitrate theo RTT/loss.
- [ ] Decode/present; chọn monitor; fullscreen/window; overlay thống kê khi bật debug.
- [ ] Điều khiển từ xa qua `screen_control` + `input`; chỉ báo trên máy bị chia sẻ.
- [ ] Đo glass-to-glass; soak 8h.

**Skill**: `/screen-streaming`, `/testing-and-perf`.
**Subagent**: `platform-engineer` + `protocol-engineer`.

**Exit**: 1080p60 p95 < 50ms trên LAN dây; mất gói 2% vẫn dùng được; 8h không rò rỉ.

**Dừng & hỏi**: nếu cần đổi codec/kiến trúc packetize (ghi ADR trước).

---

### 4.6 M5 — Màn hình phụ (rủi ro cao)

- [ ] Windows IddCx virtual display (WDK), **ký số**; cài/gỡ có đồng ý rõ ràng; không driver mồ côi.
- [ ] Linux wlroots virtual output; X11 RandR.
- [ ] macOS: ScreenCaptureKit virtual display nếu khả thi; nếu không, ghi rõ giới hạn.
- [ ] UI: thêm/bớt màn hình ảo, độ phân giải, vị trí trong bố cục.
- [ ] Test gỡ cài sạch trên máy sạch/VM.

**Skill**: `/virtual-display`, `/release-engineering`.

**Exit**: PC + laptop extend, kéo cửa sổ qua lại; gỡ cài không lỗi.

**Dừng & hỏi**: **bắt buộc** trước khi cài driver/ký số/đăng ký Microsoft.

---

### 4.7 M6 — Mobile + hoàn thiện

- [ ] **Quyết định cách tái sử dụng core**: đề xuất mặc định **UniFFI** (Rust → Kotlin/Swift); ghi ADR
      trước khi code. Không viết lại transport/pairing/permission bằng ngôn ngữ khác.
- [ ] Android: MediaProjection sender + foreground service; AccessibilityService controller; SAF file.
- [ ] iOS: ReplayKit viewer/broadcast; nhận file; **không** điều khiển toàn hệ thống.
- [ ] Ký số: Authenticode; Developer ID + notarize; gói Linux; APK/IPA.
- [ ] Updater: manifest Ed25519 + SHA-256 + HTTPS; không auto-install upstream.
- [ ] i18n vi/en; accessibility; tài liệu người dùng + troubleshooting.

**Skill**: `/release-engineering`, `/testing-and-perf`, `/permissions-and-consent`.

**Exit**: bản cài ký số từng nền tảng; cập nhật được xác minh; hướng dẫn sử dụng.

**Dừng & hỏi**: cần tài khoản/khoá ký, tài khoản Apple/Google, hoặc thay đổi phạm vi tính năng.

---

## 5. Dừng và hỏi (hard stops)

Agent **phải dừng** và xin ý kiến trước khi:

1. Cài driver, service, task khởi động, hoặc đổi firewall/network profile.
2. Dùng quyền admin/root cho bất kỳ việc gì.
3. Thêm dependency copyleft mạnh hoặc nghi vấn giấy phép.
4. Đổi wire format/ALPN/version không tương thích mà chưa có ADR.
5. Nới lỏng bất kỳ invariant nào trong `.agents/rules/security-invariants.md`.
6. Xóa dữ liệu người dùng, force-push, hoặc viết đè file chưa commit.
7. Cần khoá ký, tài khoản cloud, hoặc dịch vụ trả phí.
8. Test bảo mật đỏ nhưng muốn "tạm bỏ qua".

> Khi hỏi: nêu 2–3 phương án + **đề xuất mặc định an toàn nhất**.

---

## 6. Báo cáo, worklog, commit

Mỗi đơn vị công việc, trả lời đúng mẫu:

```text
## Đã làm
- ...

## Tệp thay đổi
- path — mô tả

## Bảo mật
- Ảnh hưởng: ...
- Đối chiếu invariant: ...

## Đã kiểm thử
- lệnh → kết quả thật (pass/fail)

## Còn lại / rủi ro
- ...

## Bước tiếp theo
- ...
```

Sau đó:

1. Ghi một mục vào `docs/09-worklog.md` (mục mới nhất lên trên).
2. Đề xuất commit Conventional Commits (`feat:`, `fix:`, `test:`, `security:`, `chore:`).
3. Không tự push nếu chưa được phép.

---

## 7. Cheat sheet

```powershell
# Điều kiện tiên quyết (chỉ kiểm tra)
powershell -ExecutionPolicy Bypass -File scripts/prereqs.ps1 -Strict

# Cổng nghiệm thu đầy đủ (bắt buộc trước khi báo xong)
powershell -ExecutionPolicy Bypass -File scripts/check.ps1 -Strict

# Kiểm tra cấu hình Antigravity
node scripts/check-agent-config.mjs

# Rust
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace

# UI
pnpm -C app install
pnpm -C app lint
pnpm -C app test
pnpm -C app build
pnpm -C app tauri dev
```

---

## 8. Prompt dán nhanh cho phiên M0

```text
Bạn là kỹ sư triển khai OmniLink trong repo này.

Đọc theo thứ tự: AGENTS.md, KICKOFF.md (mục 3–4), docs/03-security.md,
docs/05-roadmap.md, docs/09-worklog.md.

Milestone hiện tại: M0. Không làm sang M1.
1. Dùng /plan lập kế hoạch M0 và chờ tôi duyệt trước khi sửa tệp.
2. Nạp skill /bootstrap-monorepo. Dùng subagent protocol-engineer cho core/.
3. Thực hiện đúng mục "4.1 M0" trong KICKOFF.md.
4. Trước khi báo xong: chạy scripts/check.ps1 -Strict và dán kết quả thật.
5. Báo cáo theo KICKOFF.md §6, ghi docs/09-worklog.md, đề xuất commit message.
6. Dừng và chờ tôi xác nhận; không sang M1.

Nếu gặp việc cần cài hệ thống/driver/firewall/chứng chỉ: dừng và hỏi.
Không bịa kết quả test. Không nới lỏng invariant bảo mật.
```

Với milestone sau, thay `M0`/`4.1` bằng mục tương ứng.

---

## 9. Xử lý sự cố

| Triệu chứng | Nguyên nhân thường gặp | Cách xử lý |
|---|---|---|
| `cargo` not found | Chưa cài rustup hoặc terminal cũ | Mở terminal mới; `rustup default stable` |
| `link.exe` not found | Thiếu C++ workload | Cài lại VS Build Tools với `VCTools` + Windows SDK |
| `pnpm` not found | Chưa cài pnpm | `npm i -g pnpm@10` |
| Tauri trắng màn hình | Thiếu WebView2 | Cài Evergreen WebView2 |
| Build lỗi đường dẫn dài (Windows) | MAX_PATH | Bật LongPathsEnabled hoặc clone vào đường dẫn ngắn |
| Antivirus chặn `target/` | Quét realtime | Thêm loại trừ **có chủ đích** cho thư mục repo |
| Rules không nạp | Sai thư mục/frontmatter | Mở đúng repo; chạy `node scripts/check-agent-config.mjs` |
| Skills không hiện | Sai cấu trúc/thiếu `description` | `.agents/skills/<id>/SKILL.md`, một cấp; chạy validator |
| Subagent treo | Tên tool sai (known issue) | Chỉ dùng `read_file`, `edit_file`, `write_file`, `run_command`, `send_message` |
| Rule bị "demote" | Vượt 20k token always_on | Giữ `AGENTS.md` gọn; chuyển chi tiết vào `docs/` |
| Rule bị cắt | File > 24 KB | Chia nhỏ rule hoặc dùng `@[label](path)` |
| CI không chạy Rust | Chưa có `Cargo.toml` | Bình thường ở M0 trước khi tạo workspace |
| App build CI lỗi Linux | Thiếu webkit2gtk | Thêm bước `apt-get install libwebkit2gtk-4.1-dev ...` (M0) |

---

## 10. Định nghĩa "xong" toàn dự án

- Mọi invariant bảo mật có test tự động.
- Có bản build **ký số** cho Windows/macOS/Linux; APK/IPA cho mobile.
- Đạt ngân sách hiệu năng trong `docs/07-testing.md` (p95, soak 8h).
- Tài liệu người dùng + troubleshooting; i18n vi/en.
- Không còn TODO bảo mật mở; không dependency chưa rõ giấy phép.
- Gỡ cài sạch, không driver/service mồ côi.
