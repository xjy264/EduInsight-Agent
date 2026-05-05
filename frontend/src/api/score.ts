import { http, unwrap } from './http'
import type { ScoreItem } from './types'

export const scoreApi = {
  list: (examId: number, studentId: number) => unwrap<ScoreItem[]>(http.get(`/exams/${examId}/students/${studentId}/scores`)),
  save: (examId: number, studentId: number, scores: ScoreItem[]) =>
    unwrap<ScoreItem[]>(http.put(`/exams/${examId}/students/${studentId}/scores`, {
      scores: scores.map((item) => ({ questionId: item.questionId, score: item.score ?? 0 }))
    }))
}
