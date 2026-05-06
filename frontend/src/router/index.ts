import { createRouter, createWebHistory } from 'vue-router'
import AgentChatView from '../views/AgentChatView.vue'
import DashboardView from '../views/DashboardView.vue'
import LoginView from '../views/LoginView.vue'
import StudentListView from '../views/StudentListView.vue'
import StudentDetailView from '../views/StudentDetailView.vue'
import ExamListView from '../views/ExamListView.vue'
import ExamQuestionView from '../views/ExamQuestionView.vue'
import ScoreEntryView from '../views/ScoreEntryView.vue'
import StudentAnalysisView from '../views/StudentAnalysisView.vue'
import ClassAnalysisView from '../views/ClassAnalysisView.vue'
import ReportView from '../views/ReportView.vue'

const router = createRouter({
  history: createWebHistory(),
  routes: [
    { path: '/login', component: LoginView },
    { path: '/', component: AgentChatView },
    { path: '/dashboard', component: DashboardView },
    { path: '/students', component: StudentListView },
    { path: '/students/:id', component: StudentDetailView },
    { path: '/exams', component: ExamListView },
    { path: '/exams/:examId/questions', component: ExamQuestionView },
    { path: '/exams/:examId/scores', component: ScoreEntryView },
    { path: '/students/:studentId/exams/:examId/analysis', component: StudentAnalysisView },
    { path: '/reports/:reportId', component: ReportView },
    { path: '/class-analysis', component: ClassAnalysisView },
    { path: '/exams/:examId/class-analysis', component: ClassAnalysisView }
  ]
})

router.beforeEach((to) => {
  const token = localStorage.getItem('eduinsight_token')
  if (to.path !== '/login' && !token) {
    return '/login'
  }
  if (to.path === '/login' && token) {
    return '/'
  }
  return true
})

export default router
