import { useQuery } from '@tanstack/react-query'
import { NavLink, useMatch, useNavigate } from 'react-router'
import { listSeasons } from '../api/season'
import { useAuth } from '../auth/AuthProvider'
import { useSeasonTheme } from '../themes/ThemeProvider'

/** Chọn mùa: mùa hiện tại về khu thi, mùa cũ mở trang mùa đó (bọc bằng theme của mùa). Ẩn khi chưa lấy được danh sách. */
function SeasonSelect() {
  const navigate = useNavigate()
  const { data: seasons } = useQuery({ queryKey: ['seasons'], queryFn: listSeasons, retry: false })
  const slug = useMatch('/contestant/seasons/:slug')?.params.slug
  if (!seasons?.length) return null
  const active = seasons.find((s) => s.status === 'active')
  const sorted = [...seasons].sort((a, b) => (b.starts_at ?? '').localeCompare(a.starts_at ?? ''))
  return (
    <label className="season-select">
      <span className="sr-only">Chọn mùa thi</span>
      <select value={slug ?? active?.slug ?? ''} onChange={(e) => navigate(e.target.value === active?.slug ? '/contestant' : `/contestant/seasons/${e.target.value}`)}>
        {sorted.map((s) => <option key={s.slug} value={s.slug}>{s.name}</option>)}
      </select>
    </label>
  )
}

/** Menu thí sinh dùng chung; theme chỉ quyết định đặt nó ở đâu và trông thế nào (qua className). */
export function ContestantNav({ className = 'nav' }: { className?: string }) {
  const { strings } = useSeasonTheme()
  const { profile, logout } = useAuth()
  const navigate = useNavigate()

  return (
    <nav className={className} aria-label="Menu thí sinh">
      <div className="nav-links">
        <NavLink to="/contestant" end>{strings.nav.rounds}</NavLink>
        <NavLink to="/contestant/results">{strings.nav.results}</NavLink>
        <NavLink to="/contestant/leaderboard">{strings.nav.leaderboard}</NavLink>
      </div>
      <div className="nav-user">
        <SeasonSelect />
        {profile && 'mssv' in profile && (
          <span className="muted">{profile.full_name} · {profile.team_name}</span>
        )}
        <button type="button" className="btn btn-ghost btn-sm" onClick={() => logout().then(() => navigate('/login'))}>
          {strings.nav.logout}
        </button>
      </div>
    </nav>
  )
}
