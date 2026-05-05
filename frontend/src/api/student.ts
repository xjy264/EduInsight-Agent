import { http, unwrap } from './http'
import type { LearningReport, Student } from './types'

export const studentApi = {
  list: () => unwrap<Student[]>(http.get('/students')),
  get: (id: number) => unwrap<Student>(http.get(`/students/${id}`)),
  create: (data: Student) => unwrap<Student>(http.post('/students', data)),
  update: (id: number, data: Student) => unwrap<Student>(http.put(`/students/${id}`, data)),
  remove: (id: number) => unwrap<void>(http.delete(`/students/${id}`)),
  reports: (studentId: number) => unwrap<LearningReport[]>(http.get(`/students/${studentId}/reports`))
}
