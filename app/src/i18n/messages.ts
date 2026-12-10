// Externalized localization strings for OmniLink UI (Vietnamese and English).

export type Locale = 'vi' | 'en';

export interface AppMessages {
  readonly title: string;
  readonly badge: string;
  readonly subtitle: string;
  readonly languageLabel: string;
  readonly statusHeading: string;
  readonly cards: ReadonlyArray<{
    readonly label: string;
    readonly value: string;
    readonly detail: string;
  }>;
  readonly footerNote: string;
}

export const MESSAGES: Record<Locale, AppMessages> = {
  vi: {
    title: 'OmniLink',
    badge: 'M0 · Nền móng',
    subtitle:
      'Không gian điều khiển và chia sẻ đa thiết bị chạy riêng trong mạng LAN, ưu tiên ngoại tuyến.',
    languageLabel: 'Ngôn ngữ giao diện',
    statusHeading: 'Trạng thái khung ứng dụng',
    cards: [
      {
        label: 'Chế độ hoạt động',
        value: 'LAN-only · Ngoại tuyến mặc định',
        detail: 'Không tài khoản, không đám mây, không thu thập dữ liệu.',
      },
      {
        label: 'Nguyên tắc quyền',
        value: 'Mọi quyền đang tắt',
        detail: 'Chỉ máy nhận mới có thể cấp quyền; mọi kết nối mới mặc định đóng.',
      },
      {
        label: 'Lõi giao thức',
        value: 'Sẵn sàng (M0)',
        detail: 'Khung Tauri v2 đã cô lập ngữ cảnh và chặn điều hướng ngoài.',
      },
    ],
    footerNote: 'Khung nền tảng M0 đã sẵn sàng. Tính năng ghép đôi và truyền dữ liệu sẽ mở từ M1.',
  },
  en: {
    title: 'OmniLink',
    badge: 'M0 · Foundation',
    subtitle: 'Private, offline-first multi-device workspace across your local network.',
    languageLabel: 'Interface language',
    statusHeading: 'Application shell status',
    cards: [
      {
        label: 'Operating mode',
        value: 'LAN-only · Offline by default',
        detail: 'No accounts, no cloud relay, and no telemetry.',
      },
      {
        label: 'Permission model',
        value: 'All permissions off',
        detail: 'Only the receiving device grants access; fresh peers start locked down.',
      },
      {
        label: 'Protocol core',
        value: 'Ready (M0)',
        detail: 'Tauri v2 shell enforces context isolation and blocks external navigation.',
      },
    ],
    footerNote:
      'M0 foundation shell is ready. Pairing and sharing channels will be enabled starting in M1.',
  },
};
