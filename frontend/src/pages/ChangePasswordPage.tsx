import { useState, type FormEvent } from 'react'
import { useNavigate } from 'react-router'
import { adminAuth, studentAuth } from '../api/auth'
import { homeFor, useAuth } from '../auth/AuthProvider'
import { AuthCard } from './AuthCard'

/** Đổi mật khẩu (bắt buộc ở lần đăng nhập đầu, xem exam-flow.md). Backend chưa có endpoint. */
export function ChangePasswordPage() {
  const { profile, setProfile } = useAuth()
  const navigate = useNavigate()
  const [error, setError] = useState<string | null>(null)
  const [pending, setPending] = useState(false)

  async function onSubmit(e: FormEvent<HTMLFormElement>) {
    e.preventDefault()
    const form = new FormData(e.currentTarget)
    const next = String(form.get('new'))
    if (next !== String(form.get('confirm'))) return setError('Mật khẩu nhập lại không khớp.')
    if (!profile) return
    setPending(true)
    setError(null)
    try {
      await (profile.role === 'student' ? studentAuth : adminAuth).changePassword(String(form.get('current')), next)
      const updated = { ...profile, must_change_password: false }
      setProfile(updated)
      navigate(homeFor(updated), { replace: true })
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Đổi mật khẩu thất bại.')
    } finally {
      setPending(false)
    }
  }

  return (
    <AuthCard
      title="Đổi mật khẩu"
      note={profile?.must_change_password ? 'Bạn cần đổi mật khẩu trước khi tiếp tục.' : undefined}
    >
      <form className="form" onSubmit={onSubmit}>
        <label>Mật khẩu hiện tại<input name="current" type="password" required autoComplete="current-password" /></label>
        <label>Mật khẩu mới<input name="new" type="password" required minLength={8} autoComplete="new-password" /></label>
        <label>Nhập lại mật khẩu mới<input name="confirm" type="password" required autoComplete="new-password" /></label>
        {error && <p className="alert error" role="alert">{error}</p>}
        <button type="submit" className="btn btn-primary btn-block" disabled={pending}>
          {pending ? 'Đang lưu…' : 'Lưu mật khẩu'}
        </button>
      </form>
    </AuthCard>
  )
}
