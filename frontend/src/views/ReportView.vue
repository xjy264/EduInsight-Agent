<template>
  <section>
    <div class="page-header">
      <div>
        <h1 class="page-title">学情报告</h1>
        <p class="page-description">报告可编辑、保存和复制，内容基于系统分析结果生成。</p>
      </div>
      <el-button @click="$router.back()">返回</el-button>
    </div>

    <div class="work-panel" v-if="report">
      <ReportEditor :report="report" @save="save" />
    </div>
  </section>
</template>

<script setup lang="ts">
import { ElMessage } from 'element-plus'
import { onMounted, ref } from 'vue'
import { useRoute } from 'vue-router'
import { reportApi } from '../api/report'
import type { LearningReport } from '../api/types'
import ReportEditor from '../components/ReportEditor.vue'

const route = useRoute()
const report = ref<LearningReport>()

onMounted(async () => {
  report.value = await reportApi.get(Number(route.params.reportId))
})

async function save(value: LearningReport) {
  report.value = await reportApi.update(value.id, {
    reportTitle: value.reportTitle,
    reportContent: value.reportContent
  })
  ElMessage.success('报告已保存')
}
</script>
