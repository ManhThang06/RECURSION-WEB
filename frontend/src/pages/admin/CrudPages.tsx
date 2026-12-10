import { useQuery } from '@tanstack/react-query'
import { adminApi } from '../../api/admin'
import type { ContentSection } from '../../api/content'
import { themeKeys } from '../../themes/registry'
import { CrudPage } from '../../ui/crud'

// Các trang CRUD của Ban tổ chức. Mỗi trang chỉ mô tả cột và trường; logic nằm ở ui/crud.tsx.
const fmt = (iso: string | null) => (iso ? new Date(iso).toLocaleString('vi-VN', { dateStyle: 'short', timeStyle: 'short' }) : '—')
const fmtDate = (iso: string | null) => (iso ? new Date(iso).toLocaleDateString('vi-VN') : '—')
const pair = <T extends Record<string, string>>(o: T): [string, string][] => Object.entries(o)

const seasonStatus = { upcoming: 'Sắp diễn ra', active: 'Đang diễn ra', archived: 'Đã kết thúc' }
const roundStatus = { draft: 'Nháp', scheduled: 'Sắp diễn ra', running: 'Đang diễn ra', finished: 'Đã kết thúc' }
const roundType = { quiz: 'Thi cá nhân', relay: 'Truyền tin' }
const roleLabel = { student: 'Thí sinh', grader: 'Giám khảo', admin: 'Ban tổ chức' }
const sectionLabel: Record<ContentSection, string> = { fact: 'Ô giải thích', rule: 'Thể lệ', gallery: 'Hình ảnh', timeline: 'Mốc thời gian', text: 'Văn bản' }
const keyLabel = { tagline: 'Khẩu hiệu đầu trang', lead: 'Dòng giới thiệu dưới các ô', footer_org: 'Chân trang: dòng 1', footer_unit: 'Chân trang: dòng 2' }

export function AdminSeasons() {
  return (
    <CrudPage
      title="Mùa thi" resource="seasons" noun="mùa"
      defaults={{ status: 'upcoming', theme_key: 'default' }}
      sort={(a, b) => (b.starts_at ?? '').localeCompare(a.starts_at ?? '')}
      columns={[
        { label: 'Mùa', render: (s) => s.name },
        { label: 'Giao diện', render: (s) => <span className="muted">{s.theme_key}</span> },
        { label: 'Thời gian', render: (s) => <span className="muted">{fmtDate(s.starts_at)}{s.ends_at && ` – ${fmtDate(s.ends_at)}`}</span> },
        { label: 'Trạng thái', render: (s) => <span className={s.status === 'active' ? 'badge active' : 'badge'}>{seasonStatus[s.status]}</span> },
      ]}
      fields={[
        { key: 'name', label: 'Tên mùa', required: true },
        { key: 'slug', label: 'Mã mùa (dùng trong đường dẫn)', required: true },
        { key: 'theme_key', label: 'Giao diện', type: 'select', required: true, options: themeKeys.map((k) => [k, k]) },
        { key: 'status', label: 'Trạng thái', type: 'select', required: true, options: pair(seasonStatus) },
        { key: 'starts_at', label: 'Ngày bắt đầu', type: 'date' },
        { key: 'ends_at', label: 'Ngày kết thúc', type: 'date' },
      ]}
    />
  )
}

export function AdminRounds() {
  return (
    <CrudPage
      title="Vòng thi" resource="rounds" noun="vòng"
      defaults={{ round_type: 'quiz', status: 'draft' }}
      sort={(a, b) => (a.start_time ?? '9').localeCompare(b.start_time ?? '9')}
      columns={[
        { label: 'Vòng', render: (r) => r.name },
        { label: 'Hình thức', render: (r) => <span className="muted">{roundType[r.round_type]}</span> },
        { label: 'Bắt đầu', render: (r) => <span className="muted">{fmt(r.start_time)}</span> },
        { label: 'Kết thúc', render: (r) => <span className="muted">{fmt(r.end_time)}</span> },
        { label: 'Trạng thái', render: (r) => <span className={r.status === 'running' ? 'badge active' : 'badge'}>{roundStatus[r.status]}</span> },
      ]}
      fields={[
        { key: 'name', label: 'Tên vòng', required: true },
        { key: 'round_type', label: 'Hình thức', type: 'select', required: true, options: pair(roundType) },
        { key: 'status', label: 'Trạng thái', type: 'select', required: true, options: pair(roundStatus) },
        { key: 'start_time', label: 'Giờ bắt đầu', type: 'datetime' },
        { key: 'end_time', label: 'Giờ kết thúc', type: 'datetime' },
      ]}
    />
  )
}

export function AdminTeams() {
  return (
    <CrudPage
      title="Đội" resource="teams" noun="đội"
      columns={[{ label: 'Đội', render: (t) => t.name }, { label: 'Thành viên', render: (t) => t.members ?? 0 }]}
      fields={[{ key: 'name', label: 'Tên đội', required: true }]}
    />
  )
}

export function AdminAccounts() {
  const { data: teams } = useQuery({ queryKey: ['admin', 'teams'], queryFn: () => adminApi.list('teams') })
  const teamName = (id: number | null) => teams?.find((t) => t.id === id)?.name ?? '—'
  return (
    <CrudPage
      title="Tài khoản" resource="accounts" noun="tài khoản"
      defaults={{ role: 'student' }}
      columns={[
        { label: 'Tên đăng nhập / MSSV', render: (a) => <span className="mono">{a.username}</span> },
        { label: 'Họ tên', render: (a) => a.full_name },
        { label: 'Vai trò', render: (a) => <span className="badge">{roleLabel[a.role]}</span> },
        { label: 'Đội', render: (a) => <span className="muted">{teamName(a.team_id)}</span> },
      ]}
      fields={[
        { key: 'role', label: 'Vai trò', type: 'select', required: true, options: pair(roleLabel) },
        { key: 'username', label: 'MSSV hoặc tên đăng nhập', required: true },
        { key: 'full_name', label: 'Họ tên', required: true },
        { key: 'team_id', label: 'Đội', type: 'select', numeric: true, options: (teams ?? []).map((t) => [String(t.id), t.name]), show: (v) => v.role === 'student' },
      ]}
    />
  )
}

export function AdminQuestions() {
  const { data: rounds } = useQuery({ queryKey: ['admin', 'rounds'], queryFn: () => adminApi.list('rounds') })
  const roundName = (id: number) => rounds?.find((r) => r.id === id)?.name ?? '—'
  return (
    <CrudPage
      title="Câu hỏi" resource="questions" noun="câu hỏi"
      defaults={{ type: 'mcq', points: '1' }}
      sort={(a, b) => a.round_id - b.round_id || a.id - b.id}
      columns={[
        { label: 'Vòng', render: (q) => <span className="muted">{roundName(q.round_id)}</span> },
        { label: 'Loại', render: (q) => <span className="badge">{q.type === 'mcq' ? 'Trắc nghiệm' : 'Tự luận'}</span> },
        { label: 'Câu hỏi', render: (q) => q.text },
        { label: 'Điểm', render: (q) => q.points },
      ]}
      fields={[
        { key: 'round_id', label: 'Vòng', type: 'select', numeric: true, required: true, options: (rounds ?? []).map((r) => [String(r.id), r.name]) },
        { key: 'type', label: 'Loại', type: 'select', required: true, options: [['mcq', 'Trắc nghiệm'], ['essay', 'Tự luận']] },
        { key: 'text', label: 'Nội dung câu hỏi', type: 'textarea', required: true },
        { key: 'points', label: 'Điểm', type: 'number', required: true },
        { key: 'choices', label: 'Các đáp án', type: 'lines', hint: 'Mỗi dòng một đáp án.', show: (v) => v.type === 'mcq' },
        { key: 'answer', label: 'Đáp án đúng (số thứ tự, bắt đầu từ 1)', type: 'number', show: (v) => v.type === 'mcq' },
      ]}
    />
  )
}

/** Nội dung hiển thị trên trang giới thiệu và chân trang. */
export function AdminContent() {
  const isTimeline = (v: Record<string, string>) => v.section === 'timeline'
  return (
    <CrudPage
      title="Nội dung trang" resource="content" noun="nội dung"
      defaults={{ section: 'fact', sort: '0' }}
      sort={(a, b) => a.section.localeCompare(b.section) || a.sort - b.sort || a.id - b.id}
      columns={[
        { label: 'Mục', render: (c) => <span className="badge">{sectionLabel[c.section]}</span> },
        { label: 'Tiêu đề', render: (c) => (c.section === 'text' ? keyLabel[c.key ?? 'tagline'] : c.title) },
        { label: 'Nội dung', render: (c) => <span className="muted">{c.section === 'timeline' ? fmt(c.at) : c.body}</span> },
        { label: 'Thứ tự', render: (c) => c.sort },
      ]}
      fields={[
        { key: 'section', label: 'Mục', type: 'select', required: true, options: pair(sectionLabel) },
        { key: 'key', label: 'Vị trí văn bản', type: 'select', required: true, options: pair(keyLabel), show: (v) => v.section === 'text' },
        { key: 'title', label: 'Tiêu đề', required: true, show: (v) => v.section !== 'text' },
        { key: 'body', label: 'Nội dung', type: 'textarea', show: (v) => v.section !== 'gallery' && !isTimeline(v) },
        { key: 'at', label: 'Thời điểm', type: 'datetime', required: true, show: isTimeline },
        { key: 'sort', label: 'Thứ tự hiển thị (nhỏ lên trước)', type: 'number', required: true },
      ]}
    />
  )
}
