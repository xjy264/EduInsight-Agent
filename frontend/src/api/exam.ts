import { http, unwrap } from './http'
import type { Exam } from './types'

export const examApi = {
  list: () => unwrap<Exam[]>(http.get('/exams')),
  get: (id: number) => unwrap<Exam>(http.get(`/exams/${id}`)),
  create: (data: Exam) => unwrap<Exam>(http.post('/exams', data)),
  update: (id: number, data: Exam) => unwrap<Exam>(http.put(`/exams/${id}`, data)),
  remove: (id: number) => unwrap<void>(http.delete(`/exams/${id}`))
}
