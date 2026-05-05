<template>
  <section>
    <div class="page-header">
      <div>
        <h1 class="page-title">学生学情分析</h1>
        <p class="page-description">根据逐题得分、题型标签和知识点标签生成薄弱项诊断。</p>
      </div>
      <el-button type="primary" :disabled="!analysis || analysis.dataInsufficient" @click="generateReport">生成报告</el-button>
    </div>

    <el-alert v-if="analysis?.dataInsufficient" type="warning" :closable="false" :title="analysis.message" style="margin-bottom: 16px" />

    <div class="metric-grid">
      <div class="metric">
        <div class="metric-label">总分</div>
        <div class="metric-value">{{ analysis?.totalScore || 0 }}</div>
      </div>
      <div class="metric">
        <div class="metric-label">满分</div>
        <div class="metric-value">{{ analysis?.fullScore || 0 }}</div>
      </div>
      <div class="metric">
        <div class="metric-label">得分率</div>
        <div class="metric-value">{{ rate(analysis?.scoreRate || 0) }}</div>
      </div>
      <div class="metric">
        <div class="metric-label">薄弱知识点</div>
        <div class="metric-value">{{ analysis?.weakKnowledgePoints.length || 0 }}</div>
      </div>
    </div>

    <div class="two-column">
      <AnalysisCard title="薄弱题型 Top 3" :items="analysis?.weakQuestionTypes || []" />
      <AnalysisCard title="薄弱知识点 Top 3" :items="analysis?.weakKnowledgePoints || []" />
    </div>

    <div class="two-column" style="margin-top: 16px">
      <div class="work-panel">
        <h3>题型得分率</h3>
        <ScoreRateChart :data="analysis?.questionTypeRates || []" />
      </div>
      <div class="work-panel">
        <h3>知识点得分率</h3>
        <ScoreRateChart :data="analysis?.knowledgePointRates || []" />
      </div>
    </div>
  </section>
</template>

<script setup lang="ts">
import { ElMessage } from 'element-plus'
import { onMounted, ref } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { analysisApi } from '../api/analysis'
import { reportApi } from '../api/report'
import type { StudentAnalysis } from '../api/types'
import AnalysisCard from '../components/AnalysisCard.vue'
import ScoreRateChart from '../components/ScoreRateChart.vue'

const route = useRoute()
const router = useRouter()
const studentId = Number(route.params.studentId)
const examId = Number(route.params.examId)
const analysis = ref<StudentAnalysis>()

onMounted(async () => {
  analysis.value = await analysisApi.student(studentId, examId)
})

function rate(value: number) {
  return `${Math.round(value * 10000) / 100}%`
}

async function generateReport() {
  const result = await reportApi.generate(studentId, examId)
  ElMessage.success('报告已生成')
  router.push(`/reports/${result.report.id}`)
}
</script>
