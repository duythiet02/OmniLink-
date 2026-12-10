# OmniLink (tên tạm)

> Ứng dụng đa nền tảng, **chạy hoàn toàn trong mạng LAN, không cần Internet**, để:
> chia sẻ chuột/bàn phím, clipboard, file, âm thanh và màn hình giữa các thiết bị của **một người dùng duy nhất**.
>
> Trọng tâm: **chuyển chuột/bàn phím và màn hình sang máy khác ngay khi đưa con trỏ qua mép màn hình**, rồi quay lại tương tự — nhanh, ổn định, an toàn.

Đây là **bộ khung khởi tạo dự án** (project scaffold): tài liệu, quy ước cho AI agent, skills, CI và lộ trình. Chưa phải bản chạy được. Mã nguồn sẽ được xây theo lộ trình trong [`docs/05-roadmap.md`](docs/05-roadmap.md).

---

## 1. Mục tiêu

| Ưu tiên | Mục tiêu |
|---|---|
| P0 | KVM: dùng chung chuột/bàn phím, chuyển máy bằng mép màn hình |
| P0 | Màn hình: xem + điều khiển máy khác, và dùng máy khác làm **màn hình phụ** |
| P1 | Clipboard, gửi file/thư mục, kéo–thả |
| P1 | Bảo mật: ghép đôi có xác nhận, mã hóa, quyền theo từng tính năng |
| P2 | Âm thanh, thông báo, điều khiển điện thoại |
| P2 | Tự động hóa có kiểm soát, lịch sử hoạt động |

## 2. Nguyên tắc bất biến

1. **Offline-first**: không phụ thuộc cloud/account/telemetry. Chỉ cần chung LAN.
2. **Không tự chế crypto**: dùng thư viện chuẩn (TLS 1.3 / Noise / AES-GCM / HKDF).
3. **Quyền do máy nhận quyết định**: thiết bị kia chỉ có thể **thu hồi** hoặc **gửi yêu cầu**, không thể tự cấp quyền.
4. **Mặc định đóng**: thiết bị mới → mọi quyền chia sẻ đều tắt.
5. **Không đổi phân loại mạng/firewall của người dùng** khi không được phép.
6. **Có nút dừng khẩn cấp**: ngắt mọi điều khiển ngay lập tức.
7. **Tôn trọng giấy phép**: xem [`LICENSE-NOTES.md`](LICENSE-NOTES.md).

## 3. Kiến trúc tổng quan

```text
┌──────────────────────────────────────────────┐
│ UI (Tauri + React/TypeScript) — mỗi nền tảng │
└───────────────────┬──────────────────────────┘
                    │ IPC nội bộ (named pipe/UDS, có token)
┌───────────────────▼──────────────────────────┐
│ Core daemon (Rust)                           │
│  • Discovery (mDNS)                          │
│  • Pairing + trust store                     │
│  • Transport (QUIC + TLS 1.3, cert ghim)     │
│  • Session + Permission engine               │
│  • Kênh: input / video / audio / file / clip │
└───────┬───────────────────┬──────────┬───────┘
        │                   │          │
┌───────▼──────┐  ┌─────────▼──────┐  ┌▼───────────────┐
│ Helper đặc   │  │ Capture/Encode │  │ Virtual display│
│ quyền (input │  │ (native, GPU)  │  │ driver (IddCx/ │
│ injection)   │  │                │  │ ScreenCapture/ │
│              │  │                │  │ wlroots)       │
└──────────────┘  └────────────────┘  └────────────────┘
```

Chi tiết: [`docs/01-architecture.md`](docs/01-architecture.md).

## 4. Cấu trúc thư mục

```text
OmniLink/
├── README.md                 # file này
├── KICKOFF.md                # runbook thi công M0–M6 (đọc trước khi mở phiên)
├── AGENTS.md                 # quy ước always-on (Antigravity đọc tự động)
├── PROMPT.md                 # prompt khởi tạo dự án (dán cho agent)
├── LICENSE-NOTES.md          # hướng dẫn giấy phép & tái sử dụng
├── .editorconfig
├── .gitattributes            # chuẩn hóa xuống dòng đa nền tảng
├── .gitignore
├── docs/                     # tài liệu thiết kế (tiếng Việt)
│   ├── 00-charter.md
│   ├── 01-architecture.md
│   ├── 02-protocol.md
│   ├── 03-security.md
│   ├── 04-feature-matrix.md
│   ├── 05-roadmap.md
│   ├── 06-platform-notes.md
│   ├── 07-testing.md
│   ├── 08-build-release.md
│   ├── 09-worklog.md         # bộ nhớ giữa các phiên
│   ├── glossary.md
│   └── adr/                  # Architecture Decision Records
├── .agents/                  # chuẩn Google Antigravity
│   ├── rules/                # ràng buộc theo ngữ cảnh (frontmatter trigger)
│   ├── skills/               # quy trình multi-step (SKILL.md)
│   └── agents/               # subagent tùy chỉnh
├── scripts/
│   ├── check.ps1             # kiểm tra; -Strict là cổng milestone
│   ├── check-agent-config.mjs
│   └── prereqs.ps1           # kiểm tra công cụ (không tự cài)
└── .github/workflows/ci.yml  # CI skeleton
```

## 5. Bắt đầu nhanh

1. Cài công cụ: chạy `powershell -ExecutionPolicy Bypass -File scripts/prereqs.ps1 -Strict` và làm theo `KICKOFF.md` §1.
2. `git init -b main` rồi commit bộ khung (một lần).
3. Mở **đúng thư mục `OmniLink`** bằng Google Antigravity (để nạp `AGENTS.md`, `.agents/rules`, `.agents/skills`).
4. Xác nhận Antigravity thấy 7 rules / 10 skills / 3 agents: `node scripts/check-agent-config.mjs`.
5. Đọc [`KICKOFF.md`](KICKOFF.md) §3–4, dán prompt ở §8 để bắt đầu **M0**.
6. Cổng nghiệm thu: `powershell -ExecutionPolicy Bypass -File scripts/check.ps1 -Strict`.

## 6. Tài liệu

| File | Nội dung |
|---|---|
| [docs/00-charter.md](docs/00-charter.md) | Tầm nhìn, phạm vi, phi mục tiêu, tiêu chí thành công |
| [docs/01-architecture.md](docs/01-architecture.md) | Thành phần, luồng dữ liệu, lựa chọn công nghệ |
| [docs/02-protocol.md](docs/02-protocol.md) | Discovery, bắt tay, xác thực, đóng gói, kênh, phiên bản |
| [docs/03-security.md](docs/03-security.md) | Mô hình mối đe dọa, kiểm soát, quản lý khóa, quyền |
| [docs/04-feature-matrix.md](docs/04-feature-matrix.md) | Ma trận tính năng theo nền tảng |
| [docs/05-roadmap.md](docs/05-roadmap.md) | Mốc M0–M6 và tiêu chí hoàn thành |
| [docs/06-platform-notes.md](docs/06-platform-notes.md) | Ghi chú capture/input/driver từng OS |
| [docs/07-testing.md](docs/07-testing.md) | Chiến lược test, mục tiêu hiệu năng |
| [docs/08-build-release.md](docs/08-build-release.md) | Build, ký số, đóng gói, cập nhật |
| [docs/09-worklog.md](docs/09-worklog.md) | Nhật ký phiên làm việc (bộ nhớ dài hạn) |
| [docs/glossary.md](docs/glossary.md) | Thuật ngữ |

## 7. Chuẩn Google Antigravity

Repo này dùng đúng chuẩn Antigravity:

| Đường dẫn | Vai trò | Kích hoạt |
|---|---|---|
| `AGENTS.md` | Luật dự án | always-on, không frontmatter |
| `.agents/rules/*.md` | Ràng buộc theo ngữ cảnh | `trigger: always_on / model_decision / glob / manual` |
| `.agents/skills/<id>/SKILL.md` | Quy trình multi-step | tự phát hiện theo `description` |
| `.agents/agents/*.md` | Subagent tùy chỉnh | hiện trong agent panel |

- Mở đúng thư mục `OmniLink` làm workspace (Antigravity không quét ngược lên nếu không phải repo).
- Gọi skill trực tiếp: `/lan-transport-security`, `/input-sharing-kvm`, `/screen-streaming`, ...
- `AGENTS.md` + rules dùng chung ngân sách 20k token → chi tiết sâu để trong `docs/`.
- [`KICKOFF.md`](KICKOFF.md) là runbook thi công; [`docs/09-worklog.md`](docs/09-worklog.md) là bộ nhớ giữa các phiên.
- Cổng nghiệm thu mỗi milestone: `scripts/check.ps1 -Strict` (fail nếu thiếu toolchain/`Cargo.toml`/`app/package.json`).

Chi tiết: `AGENTS.md` mục 2.1.

## 8. Giấy phép

Dự án riêng. Nếu tái sử dụng mã GPL-3.0 (ví dụ TwinDesk), đọc [`LICENSE-NOTES.md`](LICENSE-NOTES.md).
Bản thân bộ khung này không chứa mã nguồn GPL nào.
