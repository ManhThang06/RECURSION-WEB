import { EmptyState } from '../ui'

/** Trang giữ chỗ cho tính năng chưa làm. Thay bằng trang thật khi bắt tay vào tính năng. */
export function Placeholder({ title, note }: { title: string; note?: string }) {
  return (
    <section>
      <div className="page-head">
        <h1>{title}</h1>
      </div>
      <EmptyState title={note ?? 'Chưa làm.'} />
    </section>
  )
}
