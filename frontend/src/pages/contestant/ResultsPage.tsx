import { myResults } from '../demo'

// Kết quả chỉ hiện sau khi BTC công bố (exam-flow.md). Dữ liệu mẫu.
export function ResultsPage() {
  return (
    <section>
      <div className="page-head"><h1>Kết quả</h1></div>
      <div className="table-wrap">
        <table className="table">
          <thead>
            <tr><th scope="col">Vòng</th><th scope="col" className="num">Trắc nghiệm</th><th scope="col" className="num">Tự luận</th><th scope="col">Trạng thái</th></tr>
          </thead>
          <tbody>
            {myResults.map((r) => (
              <tr key={r.round}>
                <td>{r.round}</td>
                <td className="num">{r.published ? r.mcq : '—'}</td>
                <td className="num">{r.published ? r.essay : '—'}</td>
                <td><span className={r.published ? 'badge active' : 'badge'}>{r.published ? 'Đã công bố' : 'Chưa công bố'}</span></td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>
    </section>
  )
}
