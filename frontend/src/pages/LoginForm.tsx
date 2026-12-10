import { useState, type FormEvent } from 'react'
import { useLocation, useNavigate } from 'react-router'
import type { Profile } from '../api/auth'
import { homeFor, useAuth } from '../auth/AuthProvider'

/** Form đăng nhập dùng chung cho thí sinh (MSSV) và BTC (username). */
export function LoginForm({
  idLabel,
  login,
}: {
  idLabel: string
  login: (id: string, password: string) => Promise<Profile>
}) {
  const { setProfile } = useAuth()
  const navigate = useNavigate()
  const from = (useLocation().state as { from?: string } | null)?.from
  const [error, setError] = useState<string | null>(null)
  const [pending, setPending] = useState(false)

  async function onSubmit(e: FormEvent<HTMLFormElement>) {
    e.preventDefault()
    const form = new FormData(e.currentTarget)
    setPending(true)
    setError(null)
    try {
      const profile = await login(String(form.get('id')), String(form.get('password')))
      setProfile(profile)
      navigate(profile.must_change_password ? '/change-password' : (from ?? homeFor(profile)), { replace: true })
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Đăng nhập thất bại.')
    } finally {
      setPending(false)
    }
  }

  return (
    <form className="form" onSubmit={onSubmit}>
      <label>
        {idLabel}
        <input name="id" required autoComplete="username" autoFocus />
      </label>
      <label>
        Mật khẩu
        <input name="password" type="password" required autoComplete="current-password" />
      </label>
      {error && <p className="alert error" role="alert">{error}</p>}
      <button type="submit" className="btn btn-primary btn-block" disabled={pending}>{pending ? 'Đang đăng nhập…' : 'Đăng nhập'}</button>
    </form>
  )
}
