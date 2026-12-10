import { ADMIN_API, USER_API, api } from './client'

export type Role = 'student' | 'admin' | 'grader'

export interface StudentProfile {
  id: number
  mssv: string
  full_name: string
  team_id: number
  team_name: string
  role: 'student'
  /** Mục tiêu (exam-flow.md): backend chưa trả cờ này. */
  must_change_password?: boolean
}

export interface AdminProfile {
  id: number
  username: string
  full_name: string
  /** Backend hiện chỉ có 'admin'; 'grader' là mục tiêu (roles-permissions.md). */
  role: 'admin' | 'grader'
  must_change_password?: boolean
}

export type Profile = StudentProfile | AdminProfile

export const studentAuth = {
  login: (mssv: string, password: string) =>
    api<StudentProfile>(`${USER_API}/auth/login`, { method: 'POST', body: { mssv, password } }),
  logout: () => api(`${USER_API}/auth/logout`, { method: 'POST' }),
  me: () => api<StudentProfile>(`${USER_API}/auth/me`),
  // TODO(backend): endpoint chưa tồn tại, xem docs/context/open-decisions.md.
  changePassword: (current_password: string, new_password: string) =>
    api(`${USER_API}/auth/change-password`, { method: 'POST', body: { current_password, new_password } }),
}

export const adminAuth = {
  login: (username: string, password: string) =>
    api<AdminProfile>(`${ADMIN_API}/auth/login`, { method: 'POST', body: { username, password } }),
  logout: () => api(`${ADMIN_API}/auth/logout`, { method: 'POST' }),
  me: () => api<AdminProfile>(`${ADMIN_API}/auth/me`),
  // TODO(backend): endpoint chưa tồn tại.
  changePassword: (current_password: string, new_password: string) =>
    api(`${ADMIN_API}/auth/change-password`, { method: 'POST', body: { current_password, new_password } }),
}
