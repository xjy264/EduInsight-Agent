<template>
  <el-table :data="modelValue" border>
    <el-table-column prop="questionNo" label="题号" width="80">
      <template #default="{ row }">
        <el-input v-model="row.questionNo" />
      </template>
    </el-table-column>
    <el-table-column prop="questionText" label="题干" min-width="260">
      <template #default="{ row }">
        <el-input v-model="row.questionText" type="textarea" :rows="2" />
      </template>
    </el-table-column>
    <el-table-column prop="fullScore" label="满分" width="110">
      <template #default="{ row }">
        <el-input-number v-model="row.fullScore" :min="0" :precision="1" />
      </template>
    </el-table-column>
    <el-table-column prop="questionType" label="题型" width="140">
      <template #default="{ row }">
        <el-input v-model="row.questionType" />
      </template>
    </el-table-column>
    <el-table-column prop="mainKnowledgePoint" label="主知识点" width="180">
      <template #default="{ row }">
        <el-input v-model="row.mainKnowledgePoint" />
      </template>
    </el-table-column>
    <el-table-column prop="difficulty" label="难度" width="120">
      <template #default="{ row }">
        <el-select v-model="row.difficulty">
          <el-option label="简单" value="简单" />
          <el-option label="中等" value="中等" />
          <el-option label="较难" value="较难" />
          <el-option label="困难" value="困难" />
        </el-select>
      </template>
    </el-table-column>
    <el-table-column label="确认" width="90">
      <template #default="{ row }">
        <el-checkbox v-model="row.teacherConfirmed" />
      </template>
    </el-table-column>
    <el-table-column label="操作" width="100">
      <template #default="{ row }">
        <el-button type="primary" link @click="$emit('save', row)">保存</el-button>
      </template>
    </el-table-column>
  </el-table>
</template>

<script setup lang="ts">
import type { Question } from '../api/types'

defineProps<{
  modelValue: Question[]
}>()

defineEmits<{
  save: [question: Question]
}>()
</script>
