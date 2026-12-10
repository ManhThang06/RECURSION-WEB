import { Link, Outlet, createBrowserRouter } from 'react-router'
import { RequireRole } from './auth/RequireRole'
import { StaffLayout, adminNav, graderNav } from './layouts/StaffLayout'
import { ChangePasswordPage } from './pages/ChangePasswordPage'
import { IntroPage } from './pages/IntroPage'
import { Placeholder } from './pages/Placeholder'
import { StaffLoginPage } from './pages/StaffLoginPage'
import { StudentLoginPage } from './pages/StudentLoginPage'
import { ExamPage } from './pages/contestant/ExamPage'
import { ResultsPage } from './pages/contestant/ResultsPage'
import { LeaderboardPage } from './pages/LeaderboardPage'
import {AdminOverview, AdminProctoring, AdminPublish, Grading } from './pages/admin/AdminPages'
import { AdminAccounts, AdminContent, AdminQuestions, AdminRounds, AdminSeasons, AdminTeams } from './pages/admin/CrudPages'
import { RoundsPage } from './pages/contestant/RoundsPage'
import { SeasonArchivePage } from './pages/contestant/SeasonArchivePage'
import { SeasonsPage } from './pages/contestant/SeasonsPage'
import { SeasonThemeProvider, useSeasonTheme } from './themes/ThemeProvider'
import { Backdrop, Loading } from './ui'

/** Khu vực dùng theme mùa: trang giới thiệu, đăng nhập thí sinh và mọi trang thí sinh. */
function SeasonArea() {
  return (
    <SeasonThemeProvider>
      <Outlet />
    </SeasonThemeProvider>
  )
}

function ContestantShell() {
  const { ContestantLayout } = useSeasonTheme()
  return (
    <ContestantLayout>
      <Outlet />
    </ContestantLayout>
  )
}

export const router = createBrowserRouter([
  { path: '/admin/login', element: <StaffLoginPage /> },
  {
    element: <RequireRole />,
    children: [{ path: '/change-password', element: <ChangePasswordPage /> }],
  },
  {
    element: <SeasonArea />,
    children: [
      { path: '/', element: <IntroPage /> },
      { path: '/login', element: <StudentLoginPage /> },
      // Bảng mẫu giao diện: chỉ có khi chạy dev/mock, không vào bản build.
      ...(import.meta.env.DEV
        ? [{ path: '/dev/ui', hydrateFallbackElement: <Loading />, lazy: async () => ({ Component: (await import('./pages/dev/UiGallery')).UiGallery }) }]
        : []),
      {
        path: '/contestant',
        element: <RequireRole roles={['student']} />,
        children: [
          { path: 'rounds/:roundId/exam', element: <ExamPage /> },
          // Mùa cũ dùng theme của chính mùa đó nên nằm ngoài ContestantShell.
          { path: 'seasons/:slug', element: <SeasonArchivePage /> },
          {
            element: <ContestantShell />,
            children: [
              { index: true, element: <RoundsPage /> },
              { path: 'results', element: <ResultsPage /> },
              { path: 'leaderboard', element: <LeaderboardPage animate /> },
              { path: 'seasons', element: <SeasonsPage /> },
            ],
          },
        ],
      },
    ],
  },
  {
    path: '/admin',
    element: <RequireRole roles={['admin']} loginPath="/admin/login" />,
    children: [
      {
        element: <StaffLayout title="Ban tổ chức" items={adminNav} />,
        children: [
          { index: true, element: <AdminOverview /> },
          { path: 'seasons', element: <AdminSeasons /> },
          { path: 'rounds', element: <AdminRounds /> },
          { path: 'teams', element: <AdminTeams /> },
          { path: 'accounts', element: <AdminAccounts /> },
          { path: 'questions', element: <AdminQuestions /> },
          { path: 'content', element: <AdminContent /> },
          { path: 'grading', element: <Grading /> },
          { path: 'proctoring', element: <AdminProctoring /> },
          { path: 'results', element: <AdminPublish /> },
          { path: 'leaderboard', element: <LeaderboardPage /> },
        ],
      },
    ],
  },
  {
    path: '/grader',
    // Backend chưa có role grader; tạm cho admin vào để xem giao diện.
    element: <RequireRole roles={['grader', 'admin']} loginPath="/admin/login" />,
    children: [
      {
        element: <StaffLayout title="Giám khảo" items={graderNav} />,
        children: [{ index: true, element: <Grading /> }],
      },
    ],
  },
  {
    path: '*',
    element: (
      <div className="layered">
        <Backdrop quiet />
        <main className="shell-main">
          <Placeholder title="Không tìm thấy trang" note="Đường dẫn này không tồn tại." />
          <Link className="btn" to="/" style={{ marginTop: 'var(--space-6)' }}>Về trang giới thiệu</Link>
        </main>
      </div>
    ),
  },
])
