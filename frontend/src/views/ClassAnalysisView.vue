<template>
  <section>
    <div class="page-header">
      <div>
        <h1 class="page-title">班级分析</h1>
        <p class="page-description">统计某次考试的班级平均分和高频薄弱项。</p>
      </div>
      <el-select v-model="examId" placeholder="选择考试" style="width: 260px" @change="loadSummary">
        <el-option v-for="exam in exams" :key="exam.id" :label="exam.examName" :value="exam.id" />
      </el-select>
    </div>

    <template v-if="summary">
      <div class="metric-grid">
        <div class="metric">
          <div class="metric-label">班级</div>
          <div class="metric-value">{{ summary.grade }}{{ summary.className }}</div>
        </div>
        <div class="metric">
          <div class="metric-label">参与学生</div>
          <div class="metric-value">{{ summary.studentCount }}</div>
        </div>
        <div class="metric">
          <div class="metric-label">平均分</div>
          <div class="metric-value">{{ summary.averageScore }}</div>
        </div>
        <div class="metric">
          <div class="metric-label">满分</div>
          <div class="metric-value">{{ summary.fullScore }}</div>
        </div>
      </div>

      <div class="two-column">
        <AnalysisCard title="高频薄弱题型" :items="summary.highFrequencyWeakQuestionTypes" />
        <AnalysisCard title="高频薄弱知识点" :items="summary.highFrequencyWeakKnowledgePoints" />
      </div>

      <div class="work-panel" style="margin-top: 16px">
        <h3>班级学情分析文本</h3>
        <p>{{ summary.summaryText }}</p>
      </div>
    </template>
  </section>
</template>

<script setup lang="ts">
import { onMounted, ref } from 'vue'
import { useRoute } from 'vue-router'
import { analysisApi } from '../api/analysis'
import { examApi } from '../api/exam'
import type { ClassSummary, Exam } from '../api/types'
import AnalysisCard from '../components/AnalysisCard.vue'

const route = useRoute()
const exams = ref<Exam[]>([])
const examId = ref<number>()
const summary = ref<ClassSummary>()

onMounted(async () => {
  exams.value = await examApi.list()
  examId.value = route.params.examId ? Number(route.params.examId) : exams.value[0]?.id
  await loadSummary()
})

async function loadSummary() {
  if (examId.value) {
    summary.value = await analysisApi.classSummary(examId.value)
  }
}
</script>
