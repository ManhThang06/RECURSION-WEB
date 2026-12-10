import { adminAuth } from '../api/auth'
import { AuthCard } from './AuthCard'
import { LoginForm } from './LoginForm'

// Backend hiện chỉ có tài khoản BTC (admin-services). Giám khảo sẽ dùng chung trang này khi có role grader.
export function StaffLoginPage() {
  return (
    <AuthCard title="Ban tổ chức" note="Đăng nhập cho BTC và giám khảo">
      <LoginForm idLabel="Tên đăng nhập" login={adminAuth.login} />
    </AuthCard>
  )
}
