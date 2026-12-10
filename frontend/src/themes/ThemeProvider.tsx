import { useQuery } from '@tanstack/react-query'
import { createContext, useContext, type ReactNode } from 'react'
import { getCurrentSeason } from '../api/season'
import { Loading } from '../ui'
import { DEFAULT_THEME_KEY, loadTheme } from './registry'
import type { SeasonTheme } from './types'

const ThemeContext = createContext<SeasonTheme | null>(null)

// Thứ tự chọn theme: ?theme=<key> (xem trước khi thiết kế) → theme_key của mùa hiện tại → VITE_DEFAULT_THEME → default.
async function resolveThemeKey(): Promise<string> {
  const preview = new URLSearchParams(window.location.search).get('theme')
  if (preview) return preview
  const season = await getCurrentSeason().catch(() => null)
  return season?.theme_key ?? import.meta.env.VITE_DEFAULT_THEME ?? DEFAULT_THEME_KEY
}

/**
 * Bọc khu vực thí sinh. Trang BTC/giám khảo luôn dùng token nền (index.css).
 * Truyền `themeKey` để hiện theo theme của một mùa cụ thể (ví dụ xem lại mùa trước).
 */
export function SeasonThemeProvider({ themeKey, children }: { themeKey?: string; children: ReactNode }) {
  const { data: theme } = useQuery({
    queryKey: ['season-theme', themeKey ?? 'current'],
    queryFn: async () => loadTheme(themeKey ?? (await resolveThemeKey())),
    staleTime: Infinity,
  })

  if (!theme) return <Loading />
  return (
    <ThemeContext.Provider value={theme}>
      <div className={`theme-root theme-${theme.key}`} style={theme.tokens}>
        {children}
      </div>
    </ThemeContext.Provider>
  )
}

export function useSeasonTheme() {
  const theme = useContext(ThemeContext)
  if (!theme) throw new Error('useSeasonTheme phải nằm trong <SeasonThemeProvider>')
  return theme
}
