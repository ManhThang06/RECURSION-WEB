import type { SeasonTheme } from './types'

// Tự phát hiện mọi thư mục src/themes/<theme_key>/index.ts(x): thêm mùa mới không cần sửa file này.
const modules = import.meta.glob<{ default: SeasonTheme }>('./*/index.{ts,tsx}')

const loaders = Object.fromEntries(
  Object.entries(modules).map(([path, load]) => [path.split('/')[1], load]),
)

export const DEFAULT_THEME_KEY = 'default'
export const themeKeys = Object.keys(loaders)

export async function loadTheme(key: string): Promise<SeasonTheme> {
  const load = loaders[key] ?? loaders[DEFAULT_THEME_KEY]
  return (await load()).default
}
