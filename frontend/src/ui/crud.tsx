import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query'
import { useId, useState, type ReactNode } from 'react'
import { adminApi, type Resource, type ResourceTypes } from '../api/admin'
import { EmptyState, Loading, Modal } from '.'
import { useToast } from './toast'

// Trang CRUD dùng chung cho BTC: bảng + Thêm/Sửa (hộp thoại có form) + Xoá (có xác nhận). Mô tả bằng `fields` và `columns`.
export interface Field {
  key: string
  label: string
  type?: 'text' | 'textarea' | 'number' | 'select' | 'datetime' | 'date' | 'lines'
  options?: [string, string][] // cho select: [giá trị, nhãn]
  numeric?: boolean // select trả về số (id)
  required?: boolean
  hint?: string
  show?: (v: Record<string, string>) => boolean
}
export interface Column<T> { label: string; render: (row: T) => ReactNode }

const p2 = (n: number) => String(n).padStart(2, '0')
const toLocal = (iso: string) => {
  const d = new Date(iso)
  return `${d.getFullYear()}-${p2(d.getMonth() + 1)}-${p2(d.getDate())}T${p2(d.getHours())}:${p2(d.getMinutes())}`
}

function toForm(row: Record<string, unknown> | null, fields: Field[], defaults: Record<string, string>) {
  const out: Record<string, string> = {}
  for (const f of fields) {
    const v = row?.[f.key]
    if (!row) out[f.key] = defaults[f.key] ?? ''
    else if (v == null) out[f.key] = ''
    else if (f.type === 'datetime') out[f.key] = toLocal(String(v))
    else if (f.type === 'date') out[f.key] = String(v).slice(0, 10)
    else if (f.type === 'lines') out[f.key] = (v as string[]).join('\n')
    else out[f.key] = String(v)
  }
  return out
}

function fromForm(values: Record<string, string>, fields: Field[]) {
  const out: Record<string, unknown> = {}
  for (const f of fields) {
    if (f.show && !f.show(values)) { out[f.key] = null; continue }
    const v = values[f.key].trim()
    if (f.type === 'number' || (f.type === 'select' && f.numeric)) out[f.key] = v === '' ? null : Number(v)
    else if (f.type === 'datetime') out[f.key] = v ? new Date(v).toISOString() : null
    else if (f.type === 'date') out[f.key] = v ? `${v}T00:00:00Z` : null
    else if (f.type === 'lines') out[f.key] = values[f.key].split('\n').map((s) => s.trim()).filter(Boolean)
    else out[f.key] = v === '' && f.type === 'select' ? null : v
  }
  return out
}

export function CrudPage<R extends Resource>({
  title, resource, fields, columns, defaults = {}, noun, sort,
}: {
  title: string
  resource: R
  fields: Field[]
  columns: Column<ResourceTypes[R]>[]
  defaults?: Record<string, string>
  noun: string // "vòng", "đội"… dùng trong tiêu đề hộp thoại và thông báo
  sort?: (a: ResourceTypes[R], b: ResourceTypes[R]) => number
}) {
  type Row = ResourceTypes[R]
  const toast = useToast()
  const qc = useQueryClient()
  const formId = useId()
  const { data, isLoading, error } = useQuery({ queryKey: ['admin', resource], queryFn: () => adminApi.list(resource) })
  const [editing, setEditing] = useState<Row | 'new' | null>(null)
  const [values, setValues] = useState<Record<string, string>>({})
  const [deleting, setDeleting] = useState<Row | null>(null)

  const refresh = () => Promise.all([qc.invalidateQueries({ queryKey: ['admin', resource] }), qc.invalidateQueries({ queryKey: [resource] }), qc.invalidateQueries({ queryKey: ['content'] }), qc.invalidateQueries({ queryKey: ['seasons'] })])
  const save = useMutation({
    mutationFn: (body: Record<string, unknown>) => (editing === 'new' ? adminApi.create(resource, body as Partial<Row>) : adminApi.update(resource, (editing as Row).id, body as Partial<Row>)),
    onSuccess: async () => { toast(editing === 'new' ? `Đã thêm ${noun}` : `Đã lưu ${noun}`, 'success'); setEditing(null); await refresh() },
    onError: (e: Error) => toast(e.message, 'error'),
  })
  const del = useMutation({
    mutationFn: (id: number) => adminApi.remove(resource, id),
    onSuccess: async () => { toast(`Đã xoá ${noun}`, 'success'); setDeleting(null); await refresh() },
    onError: (e: Error) => toast(e.message, 'error'),
  })

  const open = (row: Row | 'new') => {
    setValues(toForm(row === 'new' ? null : (row as unknown as Record<string, unknown>), fields, defaults))
    setEditing(row)
  }
  const rows = data ? (sort ? [...data].sort(sort) : data) : []

  return (
    <section>
      <div className="page-head toolbar">
        <h1>{title}</h1>
        <div className="cluster"><button type="button" className="btn btn-primary btn-sm" onClick={() => open('new')}>Thêm {noun}</button></div>
      </div>
      {isLoading ? <Loading /> : error ? <p className="alert error" role="alert">{error.message}</p> : rows.length === 0 ? (
        <EmptyState title={`Chưa có ${noun} nào.`} />
      ) : (
        <div className="table-wrap">
          <table className="table">
            <thead>
              <tr>{columns.map((c) => <th key={c.label} scope="col">{c.label}</th>)}<th scope="col"><span className="sr-only">Thao tác</span></th></tr>
            </thead>
            <tbody>
              {rows.map((r) => (
                <tr key={r.id}>
                  {columns.map((c) => <td key={c.label}>{c.render(r)}</td>)}
                  <td>
                    <div className="cluster" style={{ justifyContent: 'flex-end', flexWrap: 'nowrap' }}>
                      <button type="button" className="btn btn-sm" onClick={() => open(r)}>Sửa</button>
                      <button type="button" className="btn btn-sm btn-danger" onClick={() => setDeleting(r)}>Xoá</button>
                    </div>
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      )}

      <Modal
        open={editing !== null}
        onClose={() => setEditing(null)}
        title={editing === 'new' ? `Thêm ${noun}` : `Sửa ${noun}`}
        actions={
          <>
            <button type="button" className="btn btn-ghost" onClick={() => setEditing(null)}>Huỷ</button>
            <button type="submit" form={formId} className="btn btn-primary" disabled={save.isPending}>{save.isPending ? 'Đang lưu…' : 'Lưu'}</button>
          </>
        }
      >
        <form id={formId} className="form" onSubmit={(e) => { e.preventDefault(); save.mutate(fromForm(values, fields)) }}>
          {fields.filter((f) => !f.show || f.show(values)).map((f) => {
            const set = (v: string) => setValues((s) => ({ ...s, [f.key]: v }))
            const common = { value: values[f.key] ?? '', required: f.required }
            return (
              <label key={f.key}>
                {f.label}
                {f.type === 'textarea' || f.type === 'lines' ? (
                  <textarea rows={f.type === 'lines' ? 4 : 3} {...common} onChange={(e) => set(e.target.value)} />
                ) : f.type === 'select' ? (
                  <select {...common} onChange={(e) => set(e.target.value)}>
                    {!f.required && <option value="">—</option>}
                    {f.required && !values[f.key] && <option value="" disabled>Chọn…</option>}
                    {f.options?.map(([v, l]) => <option key={v} value={v}>{l}</option>)}
                  </select>
                ) : (
                  <input type={f.type === 'datetime' ? 'datetime-local' : f.type ?? 'text'} {...common} onChange={(e) => set(e.target.value)} />
                )}
                {f.hint && <span className="muted">{f.hint}</span>}
              </label>
            )
          })}
        </form>
      </Modal>

      <Modal
        open={deleting !== null}
        onClose={() => setDeleting(null)}
        title={`Xoá ${noun}?`}
        actions={
          <>
            <button type="button" className="btn btn-ghost" onClick={() => setDeleting(null)}>Huỷ</button>
            <button type="button" className="btn btn-danger" disabled={del.isPending} onClick={() => deleting && del.mutate(deleting.id)}>{del.isPending ? 'Đang xoá…' : 'Xoá'}</button>
          </>
        }
      >
        <p>Không thể hoàn tác thao tác này.</p>
      </Modal>
    </section>
  )
}
