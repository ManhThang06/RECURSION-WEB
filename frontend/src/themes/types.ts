import type { ComponentType, CSSProperties, ReactNode } from 'react'

/**
 * Hợp đồng mà mỗi theme mùa thi phải cài (docs/context/seasons-themes.md).
 * Lõi (API, auth, logic thi, chống gian lận) chỉ phụ thuộc interface này, không biết theme cụ thể.
 * Thêm phần tùy biến mới (ví dụ QuestionCard, LeaderboardView) thì khai báo ở đây và cài trong theme default.
 */
export interface SeasonTheme {
  key: string
  name: string
  /** Design tokens, áp thành CSS custom properties (--color-primary, --font-body, …) lên vùng thí sinh. */
  tokens: CSSProperties & Record<`--${string}`, string>
  /** Chuỗi hiển thị riêng của mùa (tên cuộc thi, lời chào, nhãn menu…). */
  strings: ThemeStrings
  /** Khung trang của khu vực thí sinh: header, nav, nền, hình minh họa. */
  ContestantLayout: ComponentType<{ children: ReactNode }>
  /** Trang giới thiệu cuộc thi ở `/` (công khai). `enter` là nút vào thi do lõi quyết định. */
  IntroPage: ComponentType<{ enter: { href: string; label: string } }>
  /** Khung trang đăng nhập thí sinh. */
  LoginLayout: ComponentType<{ children: ReactNode }>
}

export interface ThemeStrings {
  contestName: string
  tagline: string
  nav: { rounds: string; results: string; leaderboard: string; seasons: string; logout: string }
}
