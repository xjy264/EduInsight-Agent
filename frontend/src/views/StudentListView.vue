<template>
  <section>
    <div class="page-header">
      <div>
        <h1 class="page-title">学生管理</h1>
        <p class="page-description">维护学生基础信息，后续分析按学生班级聚合。</p>
      </div>
      <el-button type="primary" @click="openCreate">新增学生</el-button>
    </div>

    <div class="work-panel">
      <el-table :data="students" border>
        <el-table-column prop="name" label="姓名" />
        <el-table-column prop="studentNo" label="学号" />
        <el-table-column prop="grade" label="年级" width="100" />
        <el-table-column prop="className" label="班级" width="100" />
        <el-table-column prop="gender" label="性别" width="90" />
        <el-table-column label="操作" width="240">
          <template #default="{ row }">
            <el-button link type="primary" @click="$router.push(`/students/${row.id}`)">详情</el-button>
            <el-button link type="primary" @click="openEdit(row)">编辑</el-button>
            <el-button link type="danger" @click="remove(row)">删除</el-button>
          </template>
        </el-table-column>
      </el-table>
    </div>

    <el-dialog v-model="dialogVisible" :title="editing?.id ? '编辑学生' : '新增学生'" width="520px">
      <el-form :model="form" label-width="84px">
        <el-form-item label="姓名"><el-input v-model="form.name" /></el-form-item>
        <el-form-item label="学号"><el-input v-model="form.studentNo" /></el-form-item>
        <el-form-item label="年级"><el-input v-model="form.grade" /></el-form-item>
        <el-form-item label="班级"><el-input v-model="form.className" /></el-form-item>
        <el-form-item label="性别"><el-input v-model="form.gender" /></el-form-item>
        <el-form-item label="备注"><el-input v-model="form.remark" type="textarea" /></el-form-item>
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
import { studentApi } from '../api/student'
import type { Student } from '../api/types'

const students = ref<Student[]>([])
const dialogVisible = ref(false)
const editing = ref<Student | null>(null)
const form = reactive<Student>({ name: '', studentNo: '', grade: '初二', className: '2班', gender: '', remark: '' })

onMounted(load)

async function load() {
  students.value = await studentApi.list()
}

function openCreate() {
  editing.value = null
  Object.assign(form, { name: '', studentNo: '', grade: '初二', className: '2班', gender: '', remark: '' })
  dialogVisible.value = true
}

function openEdit(row: Student) {
  editing.value = row
  Object.assign(form, row)
  dialogVisible.value = true
}

async function save() {
  if (editing.value?.id) {
    await studentApi.update(editing.value.id, form)
  } else {
    await studentApi.create(form)
  }
  ElMessage.success('保存成功')
  dialogVisible.value = false
  await load()
}

async function remove(row: Student) {
  await ElMessageBox.confirm(`确认删除学生 ${row.name}？`, '删除确认')
  await studentApi.remove(row.id!)
  ElMessage.success('删除成功')
  await load()
}
</script>
