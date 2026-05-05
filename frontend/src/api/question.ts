import { http, unwrap } from './http'
import type { Question } from './types'

export const questionApi = {
  list: (examId: number) => unwrap<Question[]>(http.get(`/exams/${examId}/questions`)),
  create: (examId: number, data: Question) => unwrap<Question>(http.post(`/exams/${examId}/questions`, data)),
  update: (questionId: number, data: Question) => unwrap<Question>(http.put(`/questions/${questionId}`, data)),
  remove: (questionId: number) => unwrap<void>(http.delete(`/questions/${questionId}`))
}
