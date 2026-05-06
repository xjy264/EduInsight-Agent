import { http, unwrap } from './http'
import type { AuthResponse, User } from './types'

export const authApi = {
  register: (username: string, password: string, displayName?: string) =>
    unwrap<AuthResponse>(http.post('/auth/register', { username, password, displayName })),
  login: (username: string, password: string) =>
    unwrap<AuthResponse>(http.post('/auth/login', { username, password })),
  me: () => unwrap<User>(http.get('/auth/me'))
}
