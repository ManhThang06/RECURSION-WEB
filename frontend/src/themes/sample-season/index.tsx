import defaultTheme from '../default'
import type { SeasonTheme } from '../types'

// Theme mẫu cho một mùa: giữ nguyên bố cục, nội dung và component của theme default, chỉ đổi màu, phông, bo góc (token).
// Xem trước: http://localhost:5173/login?theme=sample-season
// Làm mùa mới: sao chép thư mục này thành src/themes/<theme_key>/ rồi sửa token; cần đổi cả bố cục thì tự cài lại ContestantLayout/LoginLayout/IntroPage.
const theme: SeasonTheme = {
  ...defaultTheme,
  key: 'sample-season',
  name: 'Mùa mẫu',
  // Nền than, chữ giấy, nhấn cam; mọi token suy ra (chữ phụ, đường kẻ, gradient) tự tính lại.
  tokens: {
    colorScheme: 'dark',
    '--color-bg': '#0c0c0c',
    '--color-text': '#edebe4',
    '--color-primary': '#ff3b00',
    '--color-on-primary': '#0c0c0c',
    '--color-surface': '#1a1a1a',
    '--color-brand-1': '#c2410c',
    '--color-brand-2': '#9f1239',
    '--color-danger': '#ff6b5a',
    '--font-body': "'Georgia', serif",
    '--font-display': "'Georgia', serif",
    '--radius-sm': '3px',
    '--radius': '4px',
    '--radius-lg': '6px',
  },
}
export default theme
