<template>
  <div ref="chartEl" class="score-rate-chart" />
</template>

<script setup lang="ts">
import * as echarts from 'echarts'
import { onMounted, onUnmounted, ref, watch } from 'vue'
import type { Metric } from '../api/types'

const props = defineProps<{
  data: Metric[]
}>()

const chartEl = ref<HTMLDivElement>()
let chart: echarts.ECharts | null = null

onMounted(() => {
  if (chartEl.value) {
    chart = echarts.init(chartEl.value)
    render()
  }
})

onUnmounted(() => {
  chart?.dispose()
})

watch(() => props.data, render, { deep: true })

function render() {
  if (!chart) {
    return
  }
  chart.setOption({
    grid: { left: 40, right: 16, top: 20, bottom: 54 },
    xAxis: { type: 'category', data: props.data.map((item) => item.name), axisLabel: { rotate: 24 } },
    yAxis: { type: 'value', min: 0, max: 1, axisLabel: { formatter: (value: number) => `${Math.round(value * 100)}%` } },
    series: [
      {
        type: 'bar',
        data: props.data.map((item) => item.scoreRate),
        itemStyle: { color: '#2f80ed', borderRadius: [4, 4, 0, 0] }
      }
    ],
    tooltip: { trigger: 'axis' }
  })
}
</script>

<style scoped>
.score-rate-chart {
  width: 100%;
  height: 320px;
}
</style>
