import { Ticker } from '../ui/motion'
import { leaderboard } from './demo'

/** Bảng xếp hạng dùng chung cho thí sinh và BTC. Dữ liệu mẫu. Chỉ phía thí sinh có số đếm lên (animate). */
export function LeaderboardPage({ animate = false }: { animate?: boolean }) {
  return (
    <section>
      <div className="page-head"><h1>Bảng xếp hạng</h1></div>
      <div className="table-wrap">
        <table className="table">
          <thead>
            <tr><th scope="col">Hạng</th><th scope="col">Đội</th><th scope="col" className="num">Trắc nghiệm</th><th scope="col" className="num">Tự luận</th><th scope="col" className="num">Tổng</th></tr>
          </thead>
          <tbody>
            {leaderboard.map((r) => (
              <tr key={r.rank}>
                <td><span className={r.rank <= 3 ? 'rank top' : 'rank'}>{r.rank}</span></td>
                <td>{r.team}</td>
                <td className="num">{r.mcq.toFixed(2)}</td>
                <td className="num">{r.essay.toFixed(2)}</td>
                <td className="num"><strong>{animate ? <Ticker value={r.mcq + r.essay} decimals={2} /> : (r.mcq + r.essay).toFixed(2)}</strong></td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>
    </section>
  )
}
