<template>
  <div class="report-editor">
    <el-input v-model="draft.reportTitle" class="title-input" />
    <el-input v-model="draft.reportContent" type="textarea" :rows="20" />
    <div class="report-actions">
      <el-button @click="copy">复制</el-button>
      <el-button type="primary" @click="$emit('save', draft)">保存</el-button>
    </div>
  </div>
</template>

<script setup lang="ts">
import { reactive, watch } from 'vue'
import { ElMessage } from 'element-plus'
import type { LearningReport } from '../api/types'

const props = defineProps<{
  report: LearningReport
}>()

defineEmits<{
  save: [report: LearningReport]
}>()

const draft = reactive<LearningReport>({ ...props.report })

watch(
  () => props.report,
  (value) => Object.assign(draft, value),
  { deep: true }
)

async function copy() {
  await navigator.clipboard.writeText(draft.reportContent)
  ElMessage.success('已复制报告内容')
}
</script>

<style scoped>
.report-editor {
  display: grid;
  gap: 12px;
}

.title-input :deep(.el-input__wrapper) {
  font-size: 18px;
  font-weight: 700;
}

.report-actions {
  display: flex;
  justify-content: flex-end;
  gap: 10px;
}
</style>
