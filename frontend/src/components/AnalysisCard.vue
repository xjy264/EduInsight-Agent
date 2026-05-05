<template>
  <div class="analysis-card">
    <div class="analysis-card__title">{{ title }}</div>
    <el-empty v-if="items.length === 0" description="暂无数据" :image-size="72" />
    <div v-else class="analysis-card__list">
      <div v-for="item in items" :key="item.name" class="analysis-card__item">
        <div>
          <div class="analysis-card__name">{{ item.name }}</div>
          <div class="analysis-card__meta">
            {{ item.score }} / {{ item.fullScore }}，{{ formatRate(item.scoreRate) }}
            <el-tag v-if="item.smallSample" size="small" type="warning">样本较少</el-tag>
          </div>
        </div>
        <el-progress :percentage="Math.round(item.scoreRate * 100)" :stroke-width="8" />
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import type { Metric } from '../api/types'

defineProps<{
  title: string
  items: Metric[]
}>()

function formatRate(value: number) {
  return `${Math.round(value * 10000) / 100}%`
}
</script>

<style scoped>
.analysis-card {
  padding: 18px;
  border: 1px solid #e5e7eb;
  border-radius: 8px;
  background: #fff;
}

.analysis-card__title {
  margin-bottom: 14px;
  font-weight: 700;
}

.analysis-card__list {
  display: grid;
  gap: 14px;
}

.analysis-card__item {
  display: grid;
  gap: 8px;
}

.analysis-card__name {
  font-weight: 650;
}

.analysis-card__meta {
  display: flex;
  align-items: center;
  gap: 8px;
  margin-top: 4px;
  color: #6b7280;
  font-size: 13px;
}
</style>
