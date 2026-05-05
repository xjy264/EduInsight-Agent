<template>
  <section>
    <div class="page-header">
      <div>
        <h1 class="page-title">考试管理</h1>
        <p class="page-description">创建考试后进入试卷解析、逐题得分录入和班级分析。</p>
      </div>
      <el-button type="primary" @click="openCreate">新增考试</el-button>
    </div>

    <div class="work-panel">
      <el-table :data="exams" border>
        <el-table-column prop="examName" label="考试名称" />
        <el-table-column prop="subject" label="科目" width="100" />
        <el-table-column prop="grade" label="年级" width="100" />
        <el-table-column prop="className" label="班级" width="100" />
        <el-table-column prop="examDate" label="日期" width="130" />
        <el-table-column label="操作" width="360">
          <template #default="{ row }">
            <el-button link type="primary" @click="$router.push(`/exams/${row.id}/questions`)">试卷</el-button>
            <el-button link type="primary" @click="$router.push(`/exams/${row.id}/scores`)">成绩</el-button>
            <el-button link type="primary" @click="$router.push(`/exams/${row.id}/class-analysis`)">班级分析</el-button>
            <el-button link type="primary" @click="openEdit(row)">编辑</el-button>
            <el-button link type="danger" @click="remove(row)">删除</el-button>
          </template>
        </el-table-column>
      </el-table>
    </div>

    <el-dialog v-model="dialogVisible" :title="editing?.id ? '编辑考试' : '新增考试'" width="560px">
      <el-form :model="form" label-width="90px">
        <el-form-item label="考试名称"><el-input v-model="form.examName" /></el-form-item>
        <el-form-item label="科目"><el-input v-model="form.subject" /></el-form-item>
        <el-form-item label="年级"><el-input v-model="form.grade" /></el-form-item>
        <el-form-item label="班级"><el-input v-model="form.className" /></el-form-item>
        <el-form-item label="日期"><el-date-picker v-model="form.examDate" value-format="YYYY-MM-DD" /></el-form-item>
        <el-form-item label="说明"><el-input v-model="form.description" type="textarea" /></el-form-item>
      </el-form>
      <template #footer>
        <el-button @click="dialogVisible = false">取消</el-button>
        <el-button type="primary" @click="save">保存</el-button>
      </template>
    </el-dialog>
  </section>
</template>

<script setup lang="ts">
import { ElMessage, ElMessageBox } from 'element-plus'
import { onMounted, reactive, ref } from 'vue'
import { examApi } from '../api/exam'
import type { Exam } from '../api/types'

const exams = ref<Exam[]>([])
const dialogVisible = ref(false)
const editing = ref<Exam | null>(null)
const form = reactive<Exam>({ examName: '', subject: '数学', grade: '初二', className: '2班', examDate: '', description: '' })

onMounted(load)

async function load() {
  exams.value = await examApi.list()
}

function openCreate() {
  editing.value = null
  Object.assign(form, { examName: '初二数学期中考试', subject: '数学', grade: '初二', className: '2班', examDate: '', description: '' })
  dialogVisible.value = true
}

function openEdit(row: Exam) {
  editing.value = row
  Object.assign(form, row)
  dialogVisible.value = true
}

async function save() {
  if (editing.value?.id) {
    await examApi.update(editing.value.id, form)
  } else {
    await examApi.create(form)
  }
  ElMessage.success('保存成功')
  dialogVisible.value = false
  await load()
}

async function remove(row: Exam) {
  await ElMessageBox.confirm(`确认删除考试 ${row.examName}？`, '删除确认')
  await examApi.remove(row.id!)
  ElMessage.success('删除成功')
  await load()
}
</script>
