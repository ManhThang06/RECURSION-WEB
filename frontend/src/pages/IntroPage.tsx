import { homeFor, useAuth } from '../auth/AuthProvider'
import { useSeasonTheme } from '../themes/ThemeProvider'

/** Trang giới thiệu công khai ở `/`. Giao diện do theme của mùa hiện tại quyết định. */
export function IntroPage() {
  const { IntroPage: ThemedIntro } = useSeasonTheme()
  const { profile } = useAuth()
  const enter = profile ? { href: homeFor(profile), label: 'Vào khu thi' } : { href: '/login', label: 'Đăng nhập' }
  return <ThemedIntro enter={enter} />
}
