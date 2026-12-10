import { ADMIN_API, api } from './client'
import type { ContentItem } from './content'
import type { Round } from './rounds'
import type { Season } from './season'

// CRUD của Ban tổ chức (role admin, quyền cao nhất). TODO(backend): các endpoint /api/v1/admin/<resource> dưới đây là đề xuất, chưa tồn tại.
export interface Team { id: number; name: string; members?: number }
export interface Account { id: number; username: string; full_name: string; role: 'student' | 'grader' | 'admin'; team_id: number | null }
export interface Question { id: number; round_id: number; type: 'mcq' | 'essay'; text: string; points: number; choices: string[]; answer: number | null /* số thứ tự đáp án đúng, từ 1 */ }

export type Resource = 'seasons' | 'rounds' | 'teams' | 'accounts' | 'questions' | 'content'
export interface ResourceTypes { seasons: Season; rounds: Round; teams: Team; accounts: Account; questions: Question; content: ContentItem }

export const adminApi = {
  list: <R extends Resource>(r: R) => api<ResourceTypes[R][]>(`${ADMIN_API}/${r}`),
  create: <R extends Resource>(r: R, body: Partial<ResourceTypes[R]>) => api<ResourceTypes[R]>(`${ADMIN_API}/${r}`, { method: 'POST', body }),
  update: <R extends Resource>(r: R, id: number, body: Partial<ResourceTypes[R]>) => api<ResourceTypes[R]>(`${ADMIN_API}/${r}/${id}`, { method: 'PUT', body }),
  remove: (r: Resource, id: number) => api<void>(`${ADMIN_API}/${r}/${id}`, { method: 'DELETE' }),
}
