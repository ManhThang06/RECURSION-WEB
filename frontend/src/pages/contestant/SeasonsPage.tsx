import { useQuery } from '@tanstack/react-query'
import { Link } from 'react-router'
import { listSeasons } from '../../api/season'
import { EmptyState, Loading } from '../../ui'

const fmt = (iso: string | null) => (iso ? new Date(iso).toLocaleDateString('vi-VN') : '?')

/** Danh sách các mùa đã qua. TODO(backend): GET /api/v1/seasons chưa có. */
export function SeasonsPage() {
  const { data, isLoading, error } = useQuery({ queryKey: ['seasons'], queryFn: listSeasons })

  if (isLoading) return <Loading />
  if (error) return <p className="alert error" role="alert">{error.message}</p>
  const past = data?.filter((s) => s.status === 'archived') ?? []
  return (
    <section>
      <div className="page-head">
        <h1>Các mùa trước</h1>
      </div>
      {past.length ? (
        <ol className="rows">
          {past.map((s, i) => (
            <li key={s.slug} className="row">
              <span className="row-index">{String(i + 1).padStart(2, '0')}</span>
              <div>
                <Link className="row-title" to={`/contestant/seasons/${s.slug}`}>{s.name}</Link>
                <p className="row-sub">{fmt(s.starts_at)} – {fmt(s.ends_at)}</p>
              </div>
            </li>
          ))}
        </ol>
      ) : (
        <EmptyState title="Chưa có mùa nào đã kết thúc." />
      )}
    </section>
  )
}
