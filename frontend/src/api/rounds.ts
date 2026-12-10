import { USER_API, api } from './client'

// Kiểu dữ liệu tối thiểu; bổ sung trường khi làm tính năng thật (API.md §5).
export interface Round {
  id: number
  name: string
  round_type: 'quiz' | 'relay'
  status: 'draft' | 'scheduled' | 'running' | 'finished'
  start_time: string | null
  end_time: string | null
}

export const studentRounds = {
  list: () => api<Round[]>(`${USER_API}/rounds`),
  get: (roundId: number) => api<Round>(`${USER_API}/rounds/${roundId}`),
  leaderboard: () => api<unknown[]>(`${USER_API}/leaderboard`),
}
