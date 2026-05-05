import { defineStore } from 'pinia'
import { ref } from 'vue'
import { examApi } from '../api/exam'
import type { Exam } from '../api/types'

export const useExamStore = defineStore('exam', () => {
  const exams = ref<Exam[]>([])

  async function loadExams() {
    exams.value = await examApi.list()
  }

  return { exams, loadExams }
})
