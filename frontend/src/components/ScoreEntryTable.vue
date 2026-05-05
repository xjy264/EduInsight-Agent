<template>
  <el-table :data="modelValue" border>
    <el-table-column prop="questionNo" label="题号" width="90" />
    <el-table-column prop="questionText" label="题干" min-width="260" show-overflow-tooltip />
    <el-table-column prop="fullScore" label="满分" width="100" />
    <el-table-column label="得分" width="180">
      <template #default="{ row }">
        <el-input-number v-model="row.score" :min="0" :max="row.fullScore" :precision="1" />
      </template>
    </el-table-column>
  </el-table>
</template>

<script setup lang="ts">
import type { ScoreItem } from '../api/types'

defineProps<{
  modelValue: ScoreItem[]
}>()
</script>
