import { http, unwrap } from './http'
import type { Question } from './types'

export const aiApi = {
  parseQuestions: (examId: number, paperText: string) => unwrap<Question[]>(http.post(`/ai/exams/${examId}/parse-questions`, { paperText })),
  analyze: (text: string) => unwrap<{ questions: Question[] }>(http.post('/ai/questions/analyze', { text }))
}
