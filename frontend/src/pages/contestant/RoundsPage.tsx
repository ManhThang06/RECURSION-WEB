import { useQuery } from '@tanstack/react-query'
import { Link } from 'react-router'
import { studentRounds, type Round } from '../../api/rounds'
import { EmptyState, Loading } from '../../ui'

const statusLabel: Record<Round['status'], string> = {
  running: 'Đang diễn ra',
  scheduled: 'Sắp diễn ra',
  finished: 'Đã kết thúc',
  draft: 'Nháp',
}

// Ví dụ nối API thật: GET /api/v1/rounds. Giao diện chi tiết để theme/feature sau.
export function RoundsPage() {
  const { data, isLoading, error } = useQuery({ queryKey: ['rounds'], queryFn: studentRounds.list })

  if (isLoading) return <Loading />
  if (error) return <p className="alert error" role="alert">{error.message}</p>
  return (
    <section>
      <div className="page-head">
        <h1>Vòng thi</h1>
      </div>
      {data?.length ? (
        <ol className="rows">
          {data.map((r, i) => (
            <li key={r.id} className="row">
              <span className="row-index">{String(i + 1).padStart(2, '0')}</span>
              <h2 className="row-title">{r.name}</h2>
              <div className="row-end">
                <span className={r.status === 'running' ? 'badge active' : 'badge'}>{statusLabel[r.status]}</span>
                {r.status === 'running' && (
                  <Link className="btn btn-primary btn-sm" to={`/contestant/rounds/${r.id}/exam`}>Vào thi</Link>
                )}
              </div>
            </li>
          ))}
        </ol>
      ) : (
        <EmptyState title="Đội của bạn chưa được gán vào vòng nào." />
      )}
    </section>
  )
}
