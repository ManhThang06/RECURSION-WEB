import { useQuery } from '@tanstack/react-query'
import { useEffect, useState, type ReactNode } from 'react'
import { Link } from 'react-router'
import { homeFor, useAuth } from '../../auth/AuthProvider'
import { listContent, type ContentKey, type ContentSection } from '../../api/content'
import { listSeasons } from '../../api/season'
import { ContestantNav } from '../../layouts/ContestantNav'
import { gallery, introFacts, introRules, introTexts } from '../../pages/demo'
import { Backdrop, HexCard, Logo } from '../../ui'
import { Beam, FadeIn, beamHost } from '../../ui/motion'
import type { SeasonTheme } from '../types'
import './default.css'

// Theme mặc định theo standee ICON: nền navy, khối lục giác nhiều lớp, nhấn cyan, gradient xanh dương → tím.
// Fallback khi mùa chưa chọn theme, và là mẫu để sao chép khi làm mùa mới.
const strings: SeasonTheme['strings'] = {
  contestName: 'Recursion',
  tagline: 'Cuộc thi kiến thức tổng hợp của CLB ICON',
  nav: { rounds: 'Vòng thi', results: 'Kết quả', leaderboard: 'Bảng xếp hạng', seasons: 'Các mùa trước', logout: 'Đăng xuất' },
}

function Brand() {
  return (
    <Link className="brand" to="/">
      <Logo plain />
      {strings.contestName}
    </Link>
  )
}

function Footer() {
  const { text } = useContent()
  const { profile } = useAuth()
  return (
    <footer className="shell-footer">
      <div className="dft-foot">
        <Link className="brand" to="/"><Logo size={32} plain />{strings.contestName}</Link>
        <p>{text('footer_org')}<br />{text('footer_unit')}</p>
        <nav aria-label="Liên kết cuối trang">
          {/* "/#…" để link chạy cả ở trang thí sinh, không chỉ trang giới thiệu */}
          <a href="/#the-le">Thể lệ</a>
          <a href="/#mua-thi">Các mùa thi</a>
          {profile ? <Link to={homeFor(profile)}>Vào khu thi</Link> : <Link to="/login">Đăng nhập</Link>}
        </nav>
      </div>
    </footer>
  )
}

function ContestantLayout({ children }: { children: ReactNode }) {
  return (
    <div className="layered dft-shell">
      <Backdrop />
      <header className="shell-header">
        <Brand />
        <ContestantNav />
      </header>
      <main className="shell-main">{children}</main>
      <Footer />
    </div>
  )
}

function LoginLayout({ children }: { children: ReactNode }) {
  const { text } = useContent()
  return (
    <div className="layered auth-page">
      <Backdrop />
      <main className="auth-card">
        <div className="auth-head">
          <Logo size={64} />
          <h1>{strings.contestName}</h1>
          <p className="muted">{text('tagline')}</p>
        </div>
        {children}
      </main>
    </div>
  )
}

// Nội dung giới thiệu là giữ chỗ (src/pages/demo.ts): BTC/nhóm UI thay bằng nội dung thật của mùa.
const fmt = (iso: string | null) => (iso ? new Date(iso).toLocaleDateString('vi-VN') : '?')

// Nội dung do BTC chỉnh ở /admin/content; chưa lấy được thì dùng mặc định trong pages/demo.ts.
function useContent() {
  const { data } = useQuery({ queryKey: ['content'], queryFn: listContent, retry: false })
  const list = (section: ContentSection) => (data ?? []).filter((c) => c.section === section).sort((a, b) => a.sort - b.sort || a.id - b.id)
  const pairs = (section: ContentSection, fallback: string[][]) => (data ? list(section).map((c) => [c.title, c.body]) : fallback)
  return {
    facts: pairs('fact', introFacts),
    rules: pairs('rule', introRules),
    gallery: data ? list('gallery').map((c) => c.title) : gallery,
    timeline: list('timeline').map((c) => ({ at: c.at ?? '', name: c.title, kind: c.body })),
    text: (key: ContentKey) => data?.find((c) => c.section === 'text' && c.key === key)?.body || introTexts[key],
  }
}

function SectionHead({ id, no, title }: { id: string; no: string; title: string }) {
  return (
    <FadeIn inView>
      <div className="dft-head">
        <span className="row-index">{no}</span>
        <h2 id={id}>{title}</h2>
      </div>
    </FadeIn>
  )
}

function Countdown({ to, name }: { to: number; name: string }) {
  const [now, setNow] = useState(Date.now)
  useEffect(() => {
    const t = setInterval(() => setNow(Date.now()), 1000)
    return () => clearInterval(t)
  }, [])
  const left = Math.max(0, Math.floor((to - now) / 1000))
  const parts: [number, string][] = [[Math.floor(left / 86400), 'ngày'], [Math.floor(left / 3600) % 24, 'giờ'], [Math.floor(left / 60) % 60, 'phút'], [left % 60, 'giây']]
  return (
    <div className="card dft-countdown" role="timer" aria-label={`Còn ${parts.map(([n, u]) => `${n} ${u}`).join(' ')} đến ${name}`}>
      <p className="dft-cd-label">Còn lại đến <b>{name}</b></p>
      <div className="dft-cd-cells" aria-hidden="true">
        {parts.map(([n, u]) => (
          <span key={u} className="dft-cd-cell"><b className="mono">{String(n).padStart(2, '0')}</b>{u}</span>
        ))}
      </div>
    </div>
  )
}

function IntroPage({ enter }: { enter: { href: string; label: string } }) {
  const { data: seasons } = useQuery({ queryKey: ['seasons'], queryFn: listSeasons, retry: false })
  const current = seasons?.find((s) => s.status === 'active')
  const past = seasons?.filter((s) => s.status === 'archived') ?? []
  const { facts, rules, gallery: photos, timeline, text } = useContent()
  const next = timeline.find((m) => Date.parse(m.at) > Date.now())
  const links = [['gioi-thieu', 'Giới thiệu'], ['the-le', 'Thể lệ'], ['hinh-anh', 'Hình ảnh'], ['mua-thi', 'Các mùa thi'], ['hien-tai', 'Cuộc thi hiện tại'], ['moc-thoi-gian', 'Mốc thời gian']]
  return (
    <div className="layered dft-shell">
      <Backdrop />
      <header className="shell-header">
        <Brand />
        <nav className="nav" aria-label="Các mục trang">
          <div className="nav-links">
            {links.map(([id, label]) => <a key={id} href={`#${id}`}>{label}</a>)}
          </div>
        </nav>
        <Link className="btn btn-primary btn-sm" to={enter.href}>{enter.label}</Link>
      </header>

      <main>
        <section className="dft-hero" id="gioi-thieu" aria-labelledby="hero-title">
          <FadeIn center><Logo size={128} /></FadeIn>
          <FadeIn center delay={0.08}><h1 id="hero-title" className="dft-title">{strings.contestName}</h1></FadeIn>
          <FadeIn center delay={0.16}><div className="hex-rule" aria-hidden="true"><span /></div></FadeIn>
          <FadeIn center delay={0.24}><p className="dft-tagline">{text('tagline')}</p></FadeIn>
          <FadeIn center delay={0.32}>
            <div className="cluster" style={{ justifyContent: 'center' }}>
              <Link className="btn btn-primary btn-lg" to={enter.href}>{enter.label}</Link>
              <a className="btn btn-lg" href="#the-le">Xem thể lệ</a>
            </div>
          </FadeIn>
        </section>

        <section className="shell-main dft-section" aria-labelledby="gt">
          <SectionHead id="gt" no="01" title="Cuộc thi là gì?" />
          <div className="honeycomb wide">
            {facts.map(([t, body], i) => (
              <HexCard key={t} number={String(i + 1).padStart(2, '0')} title={t}>{body}</HexCard>
            ))}
          </div>
          <p className="muted dft-lead">{text('lead')}</p>
        </section>

        <section className="shell-main dft-section" id="the-le" aria-labelledby="tl">
          <SectionHead id="tl" no="02" title="Thể lệ" />
          <dl className="dft-rules">
            {rules.map(([term, desc], i) => (
              <div key={term} className="dft-rule">
                <dt><span className="accent">{String(i + 1).padStart(2, '0')}</span> {term}</dt>
                <dd className="muted">{desc}</dd>
              </div>
            ))}
          </dl>
        </section>

        <section className="shell-main dft-section" id="hinh-anh" aria-labelledby="ha">
          <SectionHead id="ha" no="03" title="Hình ảnh" />
          <ul className="dft-gallery list-reset">
            {photos.map((cap, i) => (
              <li key={cap} className={`dft-photo p${i}`}>
                <div className="dft-photo-img" role="img" aria-label={`Ảnh giữ chỗ: ${cap}`} />
                <span>{cap}</span>
              </li>
            ))}
          </ul>
        </section>

        <section className="shell-main dft-section" id="mua-thi" aria-labelledby="mt">
          <SectionHead id="mt" no="04" title="Các mùa thi" />
          {past.length ? (
            <ol className="rows">
              {past.map((s, i) => (
                <li key={s.slug} className="row">
                  <span className="row-index">{String(i + 1).padStart(2, '0')}</span>
                  <div>
                    <h3 className="row-title">{s.name}</h3>
                    <p className="row-sub">{fmt(s.starts_at)} – {fmt(s.ends_at)}</p>
                  </div>
                  <span className="badge">Đã kết thúc</span>
                </li>
              ))}
            </ol>
          ) : (
            <p className="muted">Chưa có mùa nào đã kết thúc.</p>
          )}
        </section>

        <section className="shell-main dft-section" id="hien-tai" aria-labelledby="ht">
          <SectionHead id="ht" no="05" title="Cuộc thi hiện tại" />
          <div className={`card dft-current ${beamHost}`}>
            <Beam />
            <div>
              <span className="badge active">Đang diễn ra</span>
              <h3>{current?.name ?? strings.contestName}</h3>
              <p className="muted">{current ? `Bắt đầu ${fmt(current.starts_at)}` : strings.tagline}</p>
            </div>
            <Link className="btn btn-primary" to={enter.href}>{enter.label}</Link>
          </div>
        </section>

        <section className="shell-main dft-section" id="moc-thoi-gian" aria-labelledby="mtg">
          <SectionHead id="mtg" no="06" title="Mốc thời gian" />
          {next && <Countdown to={Date.parse(next.at)} name={next.name} />}
          {timeline.length > 0 ? (
            <ol className="dft-timeline list-reset">
              {timeline.map((m) => (
                <li key={m.name} className={m === next ? 'next' : Date.parse(m.at) < Date.now() ? 'past' : undefined} aria-current={m === next ? 'step' : undefined}>
                  <span className="dft-date">{new Date(m.at).toLocaleDateString('en-GB', { day: '2-digit', month: '2-digit' })}</span>
                  <h3>{m.name}</h3>
                  <p className="muted">{new Date(m.at).toLocaleTimeString('vi-VN', { hour: '2-digit', minute: '2-digit' })}{m.kind && ` · ${m.kind}`}</p>
                </li>
              ))}
            </ol>
          ) : (
            <p className="muted">BTC chưa công bố mốc thời gian.</p>
          )}
        </section>
      </main>
      <Footer />
    </div>
  )
}

const theme: SeasonTheme = {
  key: 'default',
  name: 'Mặc định',
  tokens: {}, // dùng nguyên token nền trong index.css
  strings,
  ContestantLayout,
  LoginLayout,
  IntroPage,
}
export default theme
