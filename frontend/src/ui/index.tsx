import { Link } from 'react-router'
import { useEffect, useId, useRef, type ReactNode } from 'react'

// Component dùng chung. Nút, ô nhập, card, badge, bảng, danh sách vòng (rows) là class CSS trên thẻ HTML gốc (xem ui.css);
// ở đây chỉ có những thứ cần markup hoặc hành vi riêng.

/** Lục giác đỉnh nhọn trên/dưới, tâm (cx, cy), bán kính r → chuỗi points cho <polygon>. */
const hex = (cx: number, cy: number, r: number) =>
  [-90, -30, 30, 90, 150, 210]
    .map((a) => `${(cx + r * Math.cos((a * Math.PI) / 180)).toFixed(1)},${(cy + r * Math.sin((a * Math.PI) / 180)).toFixed(1)}`)
    .join(' ')

/** Logo CLB ICON (public/logo.png, PNG nền trong suốt). `size` là chiều cao px. Đi kèm chữ nên alt rỗng. */
/** Logo; bấm vào về trang giới thiệu. `plain` khi đã nằm trong một liên kết khác. */
export function Logo({ size = 28, plain = false }: { size?: number; plain?: boolean }) {
  const img = <img src="/logo.png" alt="" height={size} width={Math.round((size * 191) / 216)} style={{ display: 'block' }} />
  return plain ? img : <Link to="/" aria-label="Về trang giới thiệu" style={{ display: 'block', textDecoration: 'none' }}>{img}</Link>
}

/**
 * Nền trang: các khối lục giác lớn chồng lớp, gradient xanh dương / cyan / tím, cùng đường viền mảnh, như standee.
 * `quiet` cho trang quản trị: ít khối và mờ hơn. Trang làm bài không dùng.
 */
export function Backdrop({ quiet = false }: { quiet?: boolean }) {
  const id = 'bd' + useId().replace(/\W/g, '')
  const o = quiet ? 0.45 : 1
  return (
    <svg className="backdrop" viewBox="0 0 1440 900" preserveAspectRatio="xMidYMid slice" aria-hidden="true">
      <defs>
        <linearGradient id={`${id}a`} x1="0" y1="0" x2="1" y2="1">
          <stop offset="0" stopColor="var(--color-primary)" />
          <stop offset="0.7" stopColor="var(--color-brand-1)" />
        </linearGradient>
        <linearGradient id={`${id}b`} x1="0" y1="0" x2="1" y2="1">
          <stop offset="0" stopColor="var(--color-brand-1)" />
          <stop offset="1" stopColor="var(--color-brand-2)" />
        </linearGradient>
        <radialGradient id={`${id}g`} cx="0.5" cy="0" r="0.8">
          <stop offset="0" stopColor="var(--color-surface)" />
          <stop offset="1" stopColor="var(--color-bg)" />
        </radialGradient>
      </defs>
      <rect width="1440" height="900" fill={`url(#${id}g)`} />
      {/* lớp sau: khối lớn mờ */}
      <polygon points={hex(1180, 120, 420)} fill="var(--color-surface)" opacity={0.7 * o} />
      <polygon points={hex(-40, 180, 300)} fill={`url(#${id}a)`} opacity={0.42 * o} />
      {!quiet && <polygon points={hex(1420, 640, 260)} fill={`url(#${id}a)`} opacity={0.38} />}
      <polygon points={hex(260, 1040, 380)} fill={`url(#${id}b)`} opacity={0.4 * o} />
      {/* lớp trước: viền mảnh */}
      <g fill="none" stroke="var(--color-primary)" strokeWidth="1.2">
        <polygon points={hex(720, 470, 560)} opacity={0.14 * o} />
        <polygon points={hex(-40, 180, 340)} opacity={0.3 * o} />
        {!quiet && <polygon points={hex(1420, 640, 300)} opacity={0.3} />}
      </g>
    </svg>
  )
}

/** Thẻ lục giác kính có số thứ tự, như các ô 01–06 trên standee. Chỉ để trình bày, không bấm được. */
export function HexCard({ number, title, children }: { number?: string; title: ReactNode; children?: ReactNode }) {
  return (
    <div className="hex">
      {number && <span className="hex-num">{number}</span>}
      <h3 className="hex-title">{title}</h3>
      {children && <p className="hex-body">{children}</p>}
    </div>
  )
}

export function Loading({ label = 'Đang tải…' }: { label?: string }) {
  return (
    <div className="loading" role="status">
      <span className="spinner" aria-hidden="true" />
      {label}
    </div>
  )
}

export function EmptyState({ title, children }: { title: string; children?: ReactNode }) {
  return (
    <div className="empty">
      <p className="empty-title">{title}</p>
      {children && <p className="text-2">{children}</p>}
    </div>
  )
}

/**
 * Hộp thoại dùng <dialog> gốc: trình duyệt tự giữ focus bên trong, Esc để đóng, trả focus khi đóng.
 * `actions` là các nút ở chân hộp thoại; nút đóng tự gọi onClose.
 */
export function Modal({
  open,
  onClose,
  title,
  children,
  actions,
}: {
  open: boolean
  onClose: () => void
  title: string
  children?: ReactNode
  actions?: ReactNode
}) {
  const ref = useRef<HTMLDialogElement>(null)
  const titleId = useId()

  useEffect(() => {
    const d = ref.current
    if (!d) return
    if (open && !d.open) d.showModal()
    if (!open && d.open) d.close()
  }, [open])

  return (
    <dialog
      ref={ref}
      className="modal"
      aria-labelledby={titleId}
      onClose={onClose}
      // Bấm ra ngoài (vào backdrop) thì đóng.
      onClick={(e) => e.target === ref.current && onClose()}
    >
      <h2 id={titleId}>{title}</h2>
      {children}
      {actions && <div className="modal-actions">{actions}</div>}
    </dialog>
  )
}
