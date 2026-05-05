import { http, unwrap } from './http'
import type { ClassSummary, StudentAnalysis } from './types'

export const analysisApi = {
  student: (studentId: number, examId: number) => unwrap<StudentAnalysis>(http.get(`/analysis/students/${studentId}/exams/${examId}`)),
  classes: () => unwrap<Array<{ grade: string; className: string }>>(http.get('/analysis/classes')),
  classSummary: (examId: number) => unwrap<ClassSummary>(http.get(`/analysis/exams/${examId}/class-summary`))
}
