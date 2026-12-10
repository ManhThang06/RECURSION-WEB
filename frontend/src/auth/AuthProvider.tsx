import { useQuery, useQueryClient } from '@tanstack/react-query'
import { createContext, useContext, type ReactNode } from 'react'
import { adminAuth, studentAuth, type Profile } from '../api/auth'
import { ApiError } from '../api/client'

// Hai service, hai cookie: thử phiên thí sinh trước rồi tới phiên BTC.
async function fetchProfile(): Promise<Profile | null> {
  for (const me of [studentAuth.me, adminAuth.me]) {
    try {
      return await me()
    } catch (e) {
      if (!(e instanceof ApiError && (e.status === 401 || e.status === 403))) throw e
    }
  }
  return null
}

const ME_KEY = ['me'] as const

interface AuthValue {
  profile: Profile | null
  isLoading: boolean
  setProfile: (p: Profile | null) => void
  logout: () => Promise<void>
}

const AuthContext = createContext<AuthValue | null>(null)

export function AuthProvider({ children }: { children: ReactNode }) {
  const qc = useQueryClient()
  const { data, isLoading } = useQuery({ queryKey: ME_KEY, queryFn: fetchProfile, staleTime: Infinity })

  const setProfile = (p: Profile | null) => qc.setQueryData(ME_KEY, p)
  const logout = async () => {
    const p = data
    await (p?.role === 'student' ? studentAuth : adminAuth).logout().catch(() => {})
    qc.clear()
    setProfile(null)
  }

  return (
    <AuthContext.Provider value={{ profile: data ?? null, isLoading, setProfile, logout }}>
      {children}
    </AuthContext.Provider>
  )
}

export function useAuth() {
  const ctx = useContext(AuthContext)
  if (!ctx) throw new Error('useAuth phải nằm trong <AuthProvider>')
  return ctx
}

/** Trang chủ theo vai trò. */
export function homeFor(profile: Profile | null) {
  switch (profile?.role) {
    case 'student':
      return '/contestant'
    case 'admin':
      return '/admin'
    case 'grader':
      return '/grader'
    default:
      return '/login'
  }
}
