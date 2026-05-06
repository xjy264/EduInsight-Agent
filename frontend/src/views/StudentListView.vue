<template>
  <section>
    <div class="page-header">
      <div>
        <h1 class="page-title">学生管理</h1>
        <p class="page-description">当前 Rust Agent MVP 使用 SQLite 演示数据，学生新增和编辑后续接入。</p>
      </div>
      <el-button type="primary" @click="$router.push('/')">回到 AI 助教</el-button>
    </div>

    <div class="work-panel">
      <el-table :data="students" border>
        <el-table-column prop="name" label="姓名" />
        <el-table-column prop="studentNo" label="学号" />
        <el-table-column prop="grade" label="年级" width="100" />
        <el-table-column prop="className" label="班级" width="100" />
        <el-table-column prop="gender" label="性别" width="90" />
        <el-table-column label="操作" width="120">
          <template #default="{ row }">
            <el-button link type="primary" @click="$router.push(`/students/${row.id}`)">详情</el-button>
          </template>
        </el-table-column>
      </el-table>
    </div>
  </section>
</template>

<script setup lang="ts">
import { onMounted, ref } from 'vue'
import { studentApi } from '../api/student'
import type { Student } from '../api/types'

const students = ref<Student[]>([])

onMounted(load)

async function load() {
  students.value = await studentApi.list()
}
</script>
