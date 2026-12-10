import { Link } from 'react-router'
import { studentAuth } from '../api/auth'
import { useSeasonTheme } from '../themes/ThemeProvider'
import { LoginForm } from './LoginForm'

export function StudentLoginPage() {
  const { LoginLayout } = useSeasonTheme()
  return (
    <LoginLayout>
      <LoginForm idLabel="MSSV" login={studentAuth.login} />
      <p className="auth-foot muted">
        Ban tổ chức / giám khảo? <Link to="/admin/login">Đăng nhập tại đây</Link>
      </p>
    </LoginLayout>
  )
}
