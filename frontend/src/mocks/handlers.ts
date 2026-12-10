import type { AdminProfile, StudentProfile } from '../api/auth'
import { ApiError } from '../api/client'
import type { Account, Question, Team } from '../api/admin'
import type { ContentItem } from '../api/content'
import { gallery, introFacts, introRules, introTexts } from '../pages/demo'
import type { Round } from '../api/rounds'
import type { Season } from '../api/season'

// Backend giả cho `npm run mock`: duyệt giao diện không cần Docker/MySQL/Rust.
// Đăng nhập với bất kỳ MSSV/mật khẩu nào. Ở /admin/login, tên đăng nhập "grader" vào vai giám khảo.
// Chuyển vai nhanh bằng ?as=student|admin|grader. Thêm endpoint giả: thêm một dòng vào `routes`.

const ROLE_KEY = 'recursion_mock_role'
type MockRole = 'student' | 'admin' | 'grader'

const asParam = new URLSearchParams(window.location.search).get('as')
if (asParam) sessionStorage.setItem(ROLE_KEY, asParam)
const role = () => sessionStorage.getItem(ROLE_KEY) as MockRole | null
const setRole = (r: MockRole | null) => (r ? sessionStorage.setItem(ROLE_KEY, r) : sessionStorage.removeItem(ROLE_KEY))

const student: StudentProfile = {
  id: 1, mssv: '52400036', full_name: 'Nguyễn Văn A', team_id: 1, team_name: 'Đội Đệ Quy', role: 'student',
}
const staff = (r: 'admin' | 'grader'): AdminProfile => ({
  id: 1, username: r, full_name: r === 'admin' ? 'Ban Tổ Chức' : 'Giám khảo A', role: r,
})

const hour = 3600_000
const rounds: Round[] = [
  { id: 1, name: 'Vòng 1 · Khởi động', round_type: 'quiz', status: 'finished', start_time: iso(-48 * hour), end_time: iso(-47 * hour) },
  { id: 2, name: 'Vòng 2 · Tăng tốc', round_type: 'quiz', status: 'running', start_time: iso(-0.25 * hour), end_time: iso(hour) },
  { id: 3, name: 'Chung kết · Truyền tin', round_type: 'relay', status: 'scheduled', start_time: iso(48 * hour), end_time: null },
]
function iso(offsetMs: number) {
  return new Date(Date.now() + offsetMs).toISOString()
}

const seasons: Season[] = [
  { id: 1, slug: '2024', name: 'Recursion 2024', theme_key: 'default', status: 'archived', starts_at: '2024-10-01T00:00:00Z', ends_at: '2024-11-30T00:00:00Z', settings: null },
  { id: 2, slug: '2025', name: 'Recursion 2025 · Mùa mẫu', theme_key: 'sample-season', status: 'archived', starts_at: '2025-10-01T00:00:00Z', ends_at: '2025-11-30T00:00:00Z', settings: null },
  { id: 3, slug: '2026', name: 'Recursion 2026', theme_key: 'default', status: 'active', starts_at: '2026-11-01T00:00:00Z', ends_at: null, settings: null },
]

const teams: Team[] = [{ id: 1, name: 'Đội Đệ Quy' }, { id: 2, name: 'Đội Con Trỏ' }, { id: 3, name: 'Đội Ngăn Xếp' }]
const accounts: Account[] = [
  { id: 1, username: '52400036', full_name: 'Nguyễn Văn A', role: 'student', team_id: 1 },
  { id: 2, username: '52400041', full_name: 'Trần Thị B', role: 'student', team_id: 1 },
  { id: 3, username: '52400087', full_name: 'Lê Văn C', role: 'student', team_id: 2 },
  { id: 4, username: 'grader', full_name: 'Giám khảo A', role: 'grader', team_id: null },
  { id: 5, username: 'admin', full_name: 'Ban Tổ Chức', role: 'admin', team_id: null },
]
const questions: Question[] = [
  { id: 1, round_id: 2, type: 'mcq', text: 'Độ phức tạp thời gian của tìm kiếm nhị phân trên mảng đã sắp xếp có n phần tử là gì?', points: 2, choices: ['O(n)', 'O(log n)', 'O(n log n)', 'O(1)'], answer: 2 },
  { id: 2, round_id: 2, type: 'essay', text: 'Trình bày khác biệt giữa đệ quy và vòng lặp.', points: 4, choices: [], answer: null },
]
const content: ContentItem[] = [
  ...introFacts.map(([title, body], i): ContentItem => ({ id: 100 + i, section: 'fact', key: null, title, body, at: null, sort: i })),
  ...introRules.map(([title, body], i): ContentItem => ({ id: 200 + i, section: 'rule', key: null, title, body, at: null, sort: i })),
  ...gallery.map((title, i): ContentItem => ({ id: 300 + i, section: 'gallery', key: null, title, body: '', at: null, sort: i })),
  { id: 400, section: 'timeline', key: null, title: 'Vòng 1 · Khởi động', body: 'Trắc nghiệm', at: iso(-48 * hour), sort: 0 },
  { id: 401, section: 'timeline', key: null, title: 'Vòng 2 · Tăng tốc', body: 'Trắc nghiệm và tự luận', at: iso(53 * hour), sort: 1 },
  { id: 402, section: 'timeline', key: null, title: 'Chung kết · Truyền tin', body: 'Thi theo đội', at: iso(144 * hour), sort: 2 },
  ...(Object.entries(introTexts) as [ContentItem['key'], string][]).map(([key, body], i): ContentItem => ({ id: 500 + i, section: 'text', key, title: '', body, at: null, sort: 0 })),
]

// CRUD của BTC trên dữ liệu trong bộ nhớ (mất khi tải lại trang). Thêm tài nguyên: thêm một dòng vào `stores`.
const stores: Record<string, { id: number }[]> = { seasons, rounds, teams, accounts, questions, content }
let nextId = 1000

const notFound = (): never => {
  throw new ApiError(404, 'NOT_FOUND', 'Không tìm thấy.')
}

const unauthorized = () => {
  throw new ApiError(401, 'UNAUTHORIZED', 'Chưa đăng nhập.')
}

const routes: Record<string, (body: any) => unknown> = {
  'POST /api/v1/auth/login': () => (setRole('student'), student),
  'POST /api/v1/admin/auth/login': (b) => {
    const r = b?.username === 'grader' ? 'grader' : 'admin'
    setRole(r)
    return staff(r)
  },
  'POST /api/v1/auth/logout': () => setRole(null),
  'POST /api/v1/admin/auth/logout': () => setRole(null),
  'GET /api/v1/auth/me': () => (role() === 'student' ? student : unauthorized()),
  'GET /api/v1/admin/auth/me': () => {
    const r = role()
    return r === 'admin' || r === 'grader' ? staff(r) : unauthorized()
  },
  'POST /api/v1/auth/change-password': () => ({ changed: true }),
  'POST /api/v1/admin/auth/change-password': () => ({ changed: true }),
  'GET /api/v1/rounds': () => rounds,
  'GET /api/v1/leaderboard': () => [],
  'GET /api/v1/season/current': () => seasons.find((s) => s.status === 'active'),
  'GET /api/v1/seasons': () => seasons,
  'GET /api/v1/content': () => content,
}

// Endpoint có tham số đường dẫn.
const patterns: [RegExp, (m: RegExpMatchArray, body: any) => unknown][] = [
  [/^GET \/api\/v1\/admin\/(\w+)$/, (m) => {
    const list = stores[m[1]] ?? notFound()
    return m[1] === 'teams' ? teams.map((t) => ({ ...t, members: accounts.filter((a) => a.team_id === t.id).length })) : list
  }],
  [/^POST \/api\/v1\/admin\/(\w+)$/, (m, b) => { const row = { ...b, id: nextId++ }; (stores[m[1]] ?? notFound()).push(row); return row }],
  [/^PUT \/api\/v1\/admin\/(\w+)\/(\d+)$/, (m, b) => { const row = (stores[m[1]] ?? notFound()).find((r) => r.id === Number(m[2])) ?? notFound(); return Object.assign(row, b, { id: row.id }) }],
  [/^DELETE \/api\/v1\/admin\/(\w+)\/(\d+)$/, (m) => { const list = stores[m[1]] ?? notFound(); const i = list.findIndex((r) => r.id === Number(m[2])); if (i < 0) notFound(); list.splice(i, 1); return null }],
  [/^GET \/api\/v1\/seasons\/([^/]+)$/, (m) => seasons.find((s) => s.slug === m[1]) ?? notFound()],
]

export async function mockApi(method: string, path: string, body: unknown): Promise<unknown> {
  await new Promise((r) => setTimeout(r, 200)) // giả độ trễ mạng để thấy trạng thái "Đang tải…"
  const key = `${method.toUpperCase()} ${path.split('?')[0]}`
  if (routes[key]) return routes[key](body)
  for (const [re, fn] of patterns) {
    const m = key.match(re)
    if (m) return fn(m, body)
  }
  throw new ApiError(404, 'MOCK_NOT_FOUND', `Chưa có dữ liệu giả cho ${method} ${path}`)
}
