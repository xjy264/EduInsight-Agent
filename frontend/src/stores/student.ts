import { defineStore } from 'pinia'
import { ref } from 'vue'
import { studentApi } from '../api/student'
import type { Student } from '../api/types'

export const useStudentStore = defineStore('student', () => {
  const students = ref<Student[]>([])

  async function loadStudents() {
    students.value = await studentApi.list()
  }

  return { students, loadStudents }
})
