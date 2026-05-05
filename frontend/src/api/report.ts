import { http, unwrap } from './http'
import type { LearningReport, StudentAnalysis } from './types'

export const reportApi = {
  generate: (studentId: number, examId: number) =>
    unwrap<{ report: LearningReport; analysis: StudentAnalysis }>(http.post(`/reports/students/${studentId}/exams/${examId}/generate`)),
  get: (reportId: number) => unwrap<LearningReport>(http.get(`/reports/${reportId}`)),
  update: (reportId: number, data: Pick<LearningReport, 'reportTitle' | 'reportContent'>) =>
    unwrap<LearningReport>(http.put(`/reports/${reportId}`, data))
}
