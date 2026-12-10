import { Navigate, Outlet, useLocation } from 'react-router'
import type { Role } from '../api/auth'
import { Loading } from '../ui'
import { homeFor, useAuth } from './AuthProvider'

/** Chặn route theo vai trò; ép đổi mật khẩu lần đầu trước mọi trang khác. */
export function RequireRole({ roles, loginPath = '/login' }: { roles?: Role[]; loginPath?: string }) {
  const { profile, isLoading } = useAuth()
  const location = useLocation()

  if (isLoading) return <Loading />
  if (!profile) return <Navigate to={loginPath} replace state={{ from: location.pathname }} />
  if (profile.must_change_password && location.pathname !== '/change-password')
    return <Navigate to="/change-password" replace />
  if (roles && !roles.includes(profile.role)) return <Navigate to={homeFor(profile)} replace />
  return <Outlet />
}
