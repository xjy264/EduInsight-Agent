<template>
  <section>
    <div class="page-header">
      <div>
        <h1 class="page-title">考试管理</h1>
        <p class="page-description">当前 Rust Agent MVP 使用 SQLite 演示考试，录分和查询优先通过 AI 助教完成。</p>
      </div>
      <el-button type="primary" @click="$router.push('/')">回到 AI 助教</el-button>
    </div>

    <div class="work-panel">
      <el-table :data="exams" border>
        <el-table-column prop="examName" label="考试名称" />
        <el-table-column prop="subject" label="科目" width="100" />
        <el-table-column prop="grade" label="年级" width="100" />
        <el-table-column prop="className" label="班级" width="100" />
        <el-table-column prop="examDate" label="日期" width="130" />
        <el-table-column label="操作" width="260">
          <template #default="{ row }">
            <el-button link type="primary" @click="$router.push(`/exams/${row.id}/questions`)">试卷</el-button>
            <el-button link type="primary" @click="$router.push(`/exams/${row.id}/scores`)">成绩</el-button>
            <el-button link type="primary" @click="$router.push(`/exams/${row.id}/class-analysis`)">班级分析</el-button>
          </template>
        </el-table-column>
      </el-table>
    </div>
  </section>
</template>

<script setup lang="ts">
import { onMounted, ref } from 'vue'
import { examApi } from '../api/exam'
import type { Exam } from '../api/types'

const exams = ref<Exam[]>([])

onMounted(load)

async function load() {
  exams.value = await examApi.list()
}
</script>
