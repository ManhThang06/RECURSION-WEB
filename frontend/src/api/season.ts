import { USER_API, api } from './client'

export interface Season {
  id: number
  slug: string
  name: string
  theme_key: string
  status: 'upcoming' | 'active' | 'archived'
  starts_at: string | null
  ends_at: string | null
  settings: Record<string, unknown> | null
}

// TODO(backend): các endpoint mùa thi đề xuất trong docs/context/seasons-themes.md, chưa tồn tại.
// ThemeProvider tự rơi về theme mặc định khi gọi lỗi.
export const getCurrentSeason = () => api<Season>(`${USER_API}/season/current`)
export const listSeasons = () => api<Season[]>(`${USER_API}/seasons`)
export const getSeason = (slug: string) => api<Season>(`${USER_API}/seasons/${slug}`)
