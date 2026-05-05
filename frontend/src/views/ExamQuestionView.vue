<template>
  <section>
    <div class="page-header">
      <div>
        <h1 class="page-title">试卷管理</h1>
        <p class="page-description">粘贴试卷文本，调用 MockAIProvider 解析题目并维护标签。</p>
      </div>
      <el-button @click="$router.push('/exams')">返回考试</el-button>
    </div>

    <div class="work-panel">
      <el-input v-model="paperText" type="textarea" :rows="8" placeholder="粘贴试卷文本，例如：1. 计算：-3 + 8 - 5。（5分）" />
      <div class="toolbar" style="margin-top: 12px">
        <span>解析后可继续手动修正题型、知识点、分值和难度。</span>
        <el-button type="primary" :loading="loading" @click="parse">AI 解析</el-button>
      </div>
    </div>

    <div class="work-panel" style="margin-top: 16px">
      <QuestionEditor v-model="questions" @save="saveQuestion" />
    </div>
  </section>
</template>

<script setup lang="ts">
import { ElMessage } from 'element-plus'
import { onMounted, ref } from 'vue'
import { useRoute } from 'vue-router'
import { aiApi } from '../api/ai'
import { questionApi } from '../api/question'
import type { Question } from '../api/types'
import QuestionEditor from '../components/QuestionEditor.vue'

const route = useRoute()
const examId = Number(route.params.examId)
const questions = ref<Question[]>([])
const loading = ref(false)
const paperText = ref(`1. 计算：-3 + 8 - 5。（5分）
2. 解方程：2x + 5 = 17。（8分）
3. 已知一次函数 y = 2x - 1，求 x = 3 时的函数值。（8分）`)

onMounted(load)

async function load() {
  questions.value = await questionApi.list(examId)
}

async function parse() {
  loading.value = true
  try {
    questions.value = await aiApi.parseQuestions(examId, paperText.value)
    ElMessage.success('AI 解析完成')
  } finally {
    loading.value = false
  }
}

async function saveQuestion(question: Question) {
  if (!question.id) {
    return
  }
  await questionApi.update(question.id, question)
  ElMessage.success('题目已保存')
  await load()
}
</script>
