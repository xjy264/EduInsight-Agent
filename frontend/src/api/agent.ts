import { http, unwrap } from './http'
import type { AgentChatResponse, AgentMessage, AgentSession, ConfirmScoreEntryResponse, ScoreEntryPreview } from './types'

export const agentApi = {
  chat: (sessionId: string, message: string) =>
    unwrap<AgentChatResponse>(http.post('/agent/chat', { sessionId, message })),
  sessions: () => unwrap<AgentSession[]>(http.get('/agent/sessions')),
  createSession: () => unwrap<AgentSession>(http.post('/agent/sessions')),
  renameSession: (sessionId: string, title: string) =>
    unwrap<AgentSession>(http.put(`/agent/sessions/${sessionId}`, { title })),
  deleteSession: (sessionId: string) => unwrap<void>(http.delete(`/agent/sessions/${sessionId}`)),
  messages: (sessionId: string) => unwrap<AgentMessage[]>(http.get(`/agent/sessions/${sessionId}/messages`)),
  confirmScoreEntry: (preview: ScoreEntryPreview) =>
    unwrap<ConfirmScoreEntryResponse>(http.post('/agent/actions/confirm-score-entry', {
      studentId: preview.student.id,
      examId: preview.exam.id,
      scores: preview.items.map((item) => ({
        questionId: item.questionId,
        score: item.score
      }))
    }))
}
