<template>
  <section>
    <div class="page-header">
      <div>
        <h1 class="page-title">逐题得分录入</h1>
        <p class="page-description">选择学生后录入每道题得分，系统会校验得分范围。</p>
      </div>
      <el-button @click="$router.push('/exams')">返回考试</el-button>
    </div>

    <div class="work-panel">
      <div class="toolbar">
        <el-select v-model="studentId" placeholder="选择学生" style="width: 240px" @change="loadScores">
          <el-option v-for="student in students" :key="student.id" :label="`${student.name}（${student.studentNo}）`" :value="student.id" />
        </el-select>
        <div>
          <span style="margin-right: 12px">当前总分：{{ totalScore }} / {{ fullScore }}</span>
          <el-button type="primary" :disabled="!studentId" @click="save">保存得分</el-button>
          <el-button :disabled="!studentId" @click="goAnalysis">查看分析</el-button>
        </div>
      </div>
      <ScoreEntryTable v-model="scores" />
    </div>
  </section>
</template>

<script setup lang="ts">
import { ElMessage } from 'element-plus'
import { computed, onMounted, ref } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { scoreApi } from '../api/score'
import { studentApi } from '../api/student'
import type { ScoreItem, Student } from '../api/types'
import ScoreEntryTable from '../components/ScoreEntryTable.vue'

const route = useRoute()
const router = useRouter()
const examId = Number(route.params.examId)
const students = ref<Student[]>([])
const studentId = ref<number>()
const scores = ref<ScoreItem[]>([])
const totalScore = computed(() => scores.value.reduce((sum, item) => sum + Number(item.score || 0), 0))
const fullScore = computed(() => scores.value.reduce((sum, item) => sum + Number(item.fullScore || 0), 0))

onMounted(async () => {
  students.value = await studentApi.list()
  studentId.value = students.value[0]?.id
  await loadScores()
})

async function loadScores() {
  if (!studentId.value) {
    return
  }
  scores.value = await scoreApi.list(examId, studentId.value)
}

async function save() {
  if (!studentId.value) {
    return
  }
  await scoreApi.save(examId, studentId.value, scores.value)
  ElMessage.success('逐题得分已保存')
  await loadScores()
}

function goAnalysis() {
  if (studentId.value) {
    router.push(`/students/${studentId.value}/exams/${examId}/analysis`)
  }
}
</script>
