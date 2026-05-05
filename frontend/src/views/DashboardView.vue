<template>
  <section>
    <div class="page-header">
      <div>
        <h1 class="page-title">教学工作台</h1>
        <p class="page-description">查看学生、考试、报告与薄弱项分析入口。</p>
      </div>
      <el-button type="primary" @click="$router.push('/exams')">进入考试管理</el-button>
    </div>

    <div class="metric-grid">
      <div class="metric">
        <div class="metric-label">学生数量</div>
        <div class="metric-value">{{ students.length }}</div>
      </div>
      <div class="metric">
        <div class="metric-label">考试数量</div>
        <div class="metric-value">{{ exams.length }}</div>
      </div>
      <div class="metric">
        <div class="metric-label">最近考试</div>
        <div class="metric-value">{{ recentExam?.examName || '-' }}</div>
      </div>
      <div class="metric">
        <div class="metric-label">最近报告</div>
        <div class="metric-value">{{ reports.length }}</div>
      </div>
    </div>

    <div class="two-column">
      <div class="work-panel">
        <div class="toolbar">
          <strong>最近考试</strong>
          <el-button link type="primary" @click="$router.push('/exams')">查看全部</el-button>
        </div>
        <el-table :data="exams.slice(0, 5)" empty-text="暂无考试">
          <el-table-column prop="examName" label="考试" />
          <el-table-column prop="subject" label="科目" width="100" />
          <el-table-column prop="className" label="班级" width="100" />
        </el-table>
      </div>
      <div class="work-panel">
        <div class="toolbar">
          <strong>快捷入口</strong>
        </div>
        <el-space wrap>
          <el-button @click="$router.push('/students')">学生管理</el-button>
          <el-button @click="$router.push('/exams')">考试管理</el-button>
          <el-button @click="$router.push('/class-analysis')">班级分析</el-button>
        </el-space>
      </div>
    </div>
  </section>
</template>

<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { examApi } from '../api/exam'
import { studentApi } from '../api/student'
import type { Exam, LearningReport, Student } from '../api/types'

const students = ref<Student[]>([])
const exams = ref<Exam[]>([])
const reports = ref<LearningReport[]>([])
const recentExam = computed(() => exams.value[0])

onMounted(async () => {
  students.value = await studentApi.list()
  exams.value = await examApi.list()
  if (students.value[0]?.id) {
    reports.value = await studentApi.reports(students.value[0].id)
  }
})
</script>
