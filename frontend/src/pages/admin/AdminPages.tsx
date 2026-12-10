import { useState } from 'react'
import { useToast } from '../../ui/toast'
import { adminRounds, essays, violations } from '../demo'

// Các trang BTC/giám khảo dùng dữ liệu mẫu (../demo) để duyệt giao diện. Nút mới chỉ hiện thông báo; nối API khi backend có.

function Head({ title, children }: { title: string; children?: React.ReactNode }) {
  return (
    <div className="page-head toolbar">
      <h1>{title}</h1>
      {children && <div className="cluster">{children}</div>}
    </div>
  )
}

export function AdminOverview() {
  const toast = useToast()
  const stats = [['Đội', '24'], ['Thí sinh', '96'], ['Vòng đang mở', '1'], ['Bài tự luận chờ chấm', '18']]
  return (
    <section>
      <Head title="Tổng quan">
        <button type="button" className="btn btn-primary btn-sm" onClick={() => toast('Đã gửi email tài khoản', 'success')}>Gửi email tài khoản</button>
      </Head>
      <dl className="stats">
        {stats.map(([k, v]) => (
          <div key={k} className="stat">
            <dt>{k}</dt>
            <dd>{v}</dd>
          </div>
        ))}
      </dl>
    </section>
  )
}

/** Chấm tự luận: dùng chung cho BTC và giám khảo. */
export function Grading() {
  const toast = useToast()
  const [current, setCurrent] = useState(essays[0].id)
  const [score, setScore] = useState('')
  const [graded, setGraded] = useState(() => new Set(essays.filter((x) => x.graded).map((x) => x.id)))
  const e = essays.find((x) => x.id === current)!
  return (
    <section>
      <Head title="Chấm tự luận" />
      <div className="grading">
        <ul className="rows grading-list">
          {essays.map((x) => (
            <li key={x.id}>
              <button type="button" className={`grading-item${x.id === current ? ' current' : ''}`} onClick={() => (setCurrent(x.id), setScore(''))}>
                <span>{x.team}</span>
                <span className={graded.has(x.id) ? 'badge active' : 'badge'}>{graded.has(x.id) ? 'Đã chấm' : 'Chưa chấm'}</span>
              </button>
            </li>
          ))}
        </ul>
        <div className="card">
          <p className="meta">{e.team}</p>
          <h2>{e.question}</h2>
          <p className="essay-text">{e.answer}</p>
          <form className="toolbar" onSubmit={(ev) => (ev.preventDefault(), setGraded((s) => new Set(s).add(e.id)), toast(`Đã lưu điểm ${score} cho ${e.team}`, 'success'))}>
            <label className="field" style={{ width: 160 }}>
              Điểm (0–10)
              <input type="number" min={0} max={10} step={0.25} required value={score} onChange={(ev) => setScore(ev.target.value)} />
            </label>
            <button type="submit" className="btn btn-primary">Lưu điểm</button>
          </form>
        </div>
      </div>
    </section>
  )
}

export function AdminProctoring() {
  return (
    <section>
      <Head title="Nhật ký gian lận" />
      <div className="table-wrap">
        <table className="table">
          <thead><tr><th scope="col">Giờ</th><th scope="col">MSSV</th><th scope="col">Đội</th><th scope="col">Sự kiện</th></tr></thead>
          <tbody>
            {violations.map((v, i) => (
              <tr key={i}>
                <td className="num" style={{ textAlign: 'left' }}>{v.time}</td>
                <td className="num" style={{ textAlign: 'left' }}>{v.mssv}</td>
                <td>{v.team}</td>
                <td><span className="badge danger">{v.event}</span></td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>
    </section>
  )
}

export function AdminPublish() {
  const toast = useToast()
  return (
    <section>
      <Head title="Công bố & xuất kết quả" />
      <div className="rows">
        {adminRounds.filter((r) => r.status !== 'scheduled').map((r) => (
          <div key={r.id} className="row row-plain">
            <div>
              <h2 className="row-title">{r.name}</h2>
              <p className="row-sub">{r.published ? 'Đã công bố' : 'Chưa công bố'}</p>
            </div>
            <div className="row-end">
              <button type="button" className="btn btn-sm" onClick={() => toast('Đã đặt lịch công bố')}>Hẹn giờ</button>
              <button type="button" className="btn btn-sm" onClick={() => toast('Đã xuất file kết quả')}>Xuất CSV</button>
              <button type="button" className="btn btn-primary btn-sm" disabled={r.published} onClick={() => toast('Đã công bố kết quả', 'success')}>Công bố ngay</button>
            </div>
          </div>
        ))}
      </div>
    </section>
  )
}
