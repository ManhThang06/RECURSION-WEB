import { USER_API, api } from './client'

// Nội dung trang giới thiệu do BTC chỉnh (CRUD ở /admin/content). TODO(backend): GET /api/v1/content chưa tồn tại;
// khi gọi lỗi hoặc rỗng, trang giới thiệu dùng nội dung mặc định trong pages/demo.ts.
export type ContentSection = 'fact' | 'rule' | 'gallery' | 'timeline' | 'text'
export type ContentKey = 'tagline' | 'lead' | 'footer_org' | 'footer_unit'

export interface ContentItem {
  id: number
  section: ContentSection
  key: ContentKey | null // chỉ dùng cho section 'text'
  title: string
  body: string
  at: string | null // chỉ dùng cho section 'timeline' (ISO 8601)
  sort: number
}

export const listContent = () => api<ContentItem[]>(`${USER_API}/content`)
