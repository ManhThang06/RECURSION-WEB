import { Link, NavLink, Outlet, useNavigate } from 'react-router'
import { useAuth } from '../auth/AuthProvider'
import { Backdrop, Logo } from '../ui'
import './staff.css'

export interface StaffNavItem {
  to: string
  label: string
  end?: boolean
  group?: string // mục liền nhau cùng group được gom thành một cụm có nhãn; không có group thì đứng riêng
}

function groupItems(items: StaffNavItem[]) {
  const out: [string | undefined, StaffNavItem[]][] = []
  for (const i of items) {
    const last = out[out.length - 1]
    if (last && i.group && last[0] === i.group) last[1].push(i)
    else out.push([i.group, [i]])
  }
  return out
}

/** Khung chung cho BTC và giám khảo: giao diện nền (index.css), không đổi theo mùa. */
export function StaffLayout({ title, items }: { title: string; items: StaffNavItem[] }) {
  const { profile, logout } = useAuth()
  const navigate = useNavigate()

  return (
    <div className="staff-shell layered">
      <Backdrop quiet />
      <aside className="staff-side">
        <Link className="brand" to="/">
          <Logo plain />
          <span>
            Recursion
            <span className="staff-role">{title}</span>
          </span>
        </Link>
        <nav className="staff-nav" aria-label={title}>
          {groupItems(items).map(([group, list]) => {
            const links = list.map((i) => <NavLink key={i.to} to={i.to} end={i.end}>{i.label}</NavLink>)
            return group ? (
              <div key={group} className="staff-group" role="group" aria-label={group}>
                <span className="staff-group-label" aria-hidden="true">{group}</span>
                {links}
              </div>
            ) : links
          })}
        </nav>
        <div className="staff-user">
          <span className="muted">{profile?.full_name}</span>
          <button type="button" className="btn btn-ghost btn-sm" onClick={() => logout().then(() => navigate('/admin/login'))}>
            Đăng xuất
          </button>
        </div>
      </aside>
      <main className="staff-main">
        <Outlet />
      </main>
    </div>
  )
}

export const adminNav: StaffNavItem[] = [
  { to: '/admin', label: 'Tổng quan', end: true },
  { to: '/admin/seasons', label: 'Mùa thi', group: 'Cuộc thi' },
  { to: '/admin/rounds', label: 'Vòng thi', group: 'Cuộc thi' },
  { to: '/admin/questions', label: 'Câu hỏi', group: 'Cuộc thi' },
  { to: '/admin/teams', label: 'Đội', group: 'Người tham gia' },
  { to: '/admin/accounts', label: 'Tài khoản', group: 'Người tham gia' },
  { to: '/admin/grading', label: 'Chấm tự luận', group: 'Chấm và kết quả' },
  { to: '/admin/proctoring', label: 'Nhật ký gian lận', group: 'Chấm và kết quả' },
  { to: '/admin/results', label: 'Công bố & xuất kết quả', group: 'Chấm và kết quả' },
  { to: '/admin/leaderboard', label: 'Bảng xếp hạng', group: 'Chấm và kết quả' },
  { to: '/admin/content', label: 'Nội dung trang', group: 'Giao diện' },
]

export const graderNav: StaffNavItem[] = [{ to: '/grader', label: 'Bài được phân công', end: true }]
