export interface Student {
  id?: number
  name: string
  studentNo: string
  grade: string
  className: string
  gender?: string
  remark?: string
}

export interface Exam {
  id?: number
  examName: string
  subject: string
  grade: string
  className: string
  examDate?: string
  description?: string
}

export interface Question {
  id?: number
  examId?: number
  questionNo: string
  questionText: string
  fullScore: number
  questionType?: string
  mainKnowledgePoint?: string
  secondaryKnowledgePoints: string[]
  abilityDimensions: string[]
  difficulty?: string
  aiConfidence?: number
  aiReason?: string
  teacherConfirmed?: boolean
}

export interface ScoreItem {
  id?: number
  questionId: number
  questionNo: string
  questionText: string
  score: number | null
  fullScore: number
}

export interface Metric {
  name: string
  score: number
  fullScore: number
  scoreRate: number
  questionCount: number
  smallSample: boolean
}

export interface StudentAnalysis {
  studentId: number
  examId: number
  totalScore: number
  fullScore: number
  scoreRate: number
  dataInsufficient: boolean
  message: string
  questionTypeRates: Metric[]
  knowledgePointRates: Metric[]
  weakQuestionTypes: Metric[]
  weakKnowledgePoints: Metric[]
  advantageQuestionTypes: Metric[]
}

export interface ClassSummary {
  examId: number
  grade: string
  className: string
  averageScore: number
  fullScore: number
  studentCount: number
  highFrequencyWeakQuestionTypes: Metric[]
  highFrequencyWeakKnowledgePoints: Metric[]
  summaryText: string
}

export interface LearningReport {
  id: number
  studentId: number
  examId: number
  reportType: string
  reportTitle: string
  reportContent: string
  reportDataJson?: string
}
