import type { ReactNode } from 'react'
import { Backdrop, Logo } from '../ui'

/** Khung thẻ giữa màn hình cho các trang không theo theme mùa (đăng nhập BTC, đổi mật khẩu). */
export function AuthCard({ title, note, children }: { title: string; note?: ReactNode; children: ReactNode }) {
  return (
    <div className="layered auth-page">
      <Backdrop quiet />
      <main className="auth-card">
        <div className="auth-head">
          <Logo size={56} />
          <h1>{title}</h1>
          {note && <p className="muted">{note}</p>}
        </div>
        {children}
      </main>
    </div>
  )
}
