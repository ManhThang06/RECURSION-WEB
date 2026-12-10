// Lớp gọi API dùng chung. Xác thực bằng cookie HttpOnly do backend đặt,
// nên frontend không lưu token: chỉ cần gửi kèm cookie (credentials: 'include').
// Phản hồi chuẩn: { data, meta: { server_time } } hoặc { error: { code, message, details } } (API.md §3.2).

export class ApiError extends Error {
  readonly status: number
  readonly code: string
  readonly details: unknown

  constructor(status: number, code: string, message: string, details?: unknown) {
    super(message)
    this.status = status
    this.code = code
    this.details = details
  }
}

export async function api<T>(
  path: string,
  init: Omit<RequestInit, 'body'> & { body?: unknown } = {},
): Promise<T> {
  const { body, headers, ...rest } = init
  if (import.meta.env.MODE === 'mock') {
    // `npm run mock`: trả dữ liệu giả, không gọi backend. Bản build thường không chứa đoạn này.
    const { mockApi } = await import('../mocks/handlers')
    return mockApi(rest.method ?? 'GET', path, body) as T
  }
  const isForm = body instanceof FormData
  const res = await fetch(path, {
    credentials: 'include',
    ...rest,
    headers: isForm || body === undefined ? headers : { 'Content-Type': 'application/json', ...headers },
    body: isForm ? body : body === undefined ? undefined : JSON.stringify(body),
  })

  const json = await res.json().catch(() => null)
  if (!res.ok) {
    const err = json?.error
    throw new ApiError(res.status, err?.code ?? 'HTTP_ERROR', err?.message ?? res.statusText, err?.details)
  }
  return json?.data as T
}

/** Tiền tố theo service (Caddy định tuyến theo đường dẫn, xem Caddyfile). */
export const USER_API = '/api/v1' // user-services :8001, role student
export const ADMIN_API = '/api/v1/admin' // admin-services :8002, role admin
