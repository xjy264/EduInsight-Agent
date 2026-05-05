<template>
  <section>
    <div class="page-header">
      <div>
        <h1 class="page-title">{{ student?.name || '学生详情' }}</h1>
        <p class="page-description">{{ student?.grade }} {{ student?.className }}，学号 {{ student?.studentNo }}</p>
      </div>
      <el-button @click="$router.push('/students')">返回列表</el-button>
    </div>

    <div class="two-column">
      <div class="work-panel">
        <h3>基础信息</h3>
        <el-descriptions :column="1" border>
          <el-descriptions-item label="姓名">{{ student?.name }}</el-descriptions-item>
          <el-descriptions-item label="学号">{{ student?.studentNo }}</el-descriptions-item>
          <el-descriptions-item label="年级">{{ student?.grade }}</el-descriptions-item>
          <el-descriptions-item label="班级">{{ student?.className }}</el-descriptions-item>
          <el-descriptions-item label="备注">{{ student?.remark || '-' }}</el-descriptions-item>
        </el-descriptions>
      </div>
      <div class="work-panel">
        <h3>报告记录</h3>
        <el-table :data="reports" empty-text="暂无报告">
          <el-table-column prop="reportTitle" label="报告标题" />
          <el-table-column label="操作" width="100">
            <template #default="{ row }">
              <el-button link type="primary" @click="$router.push(`/reports/${row.id}`)">查看</el-button>
            </template>
          </el-table-column>
        </el-table>
      </div>
    </div>
  </section>
</template>

<script setup lang="ts">
import { onMounted, ref } from 'vue'
import { useRoute } from 'vue-router'
import { studentApi } from '../api/student'
import type { LearningReport, Student } from '../api/types'

const route = useRoute()
const student = ref<Student>()
const reports = ref<LearningReport[]>([])

onMounted(async () => {
  const id = Number(route.params.id)
  student.value = await studentApi.get(id)
  reports.value = await studentApi.reports(id)
})
</script>
