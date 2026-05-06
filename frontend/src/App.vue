<template>
  <router-view v-if="isPlainRoute" />
  <el-container v-else class="app-shell">
    <el-aside class="sidebar" width="268px">
      <div class="brand">
        <div class="brand-mark">E</div>
        <div>
          <div class="brand-name">EduInsight</div>
        </div>
      </div>
      <div class="nav-section-title">工作台</div>
      <el-menu router :default-active="$route.path" class="nav-menu">
        <el-menu-item index="/dashboard">
          <el-icon><DataBoard /></el-icon>
          <span>工作台</span>
        </el-menu-item>
        <el-menu-item index="/students">
          <el-icon><User /></el-icon>
          <span>学生管理</span>
        </el-menu-item>
        <el-menu-item index="/exams">
          <el-icon><Document /></el-icon>
          <span>考试管理</span>
        </el-menu-item>
        <el-menu-item index="/class-analysis">
          <el-icon><TrendCharts /></el-icon>
          <span>班级分析</span>
        </el-menu-item>
        <el-menu-item index="/">
          <el-icon><ChatDotRound /></el-icon>
          <span>返回 AI 助教</span>
        </el-menu-item>
      </el-menu>
      <div class="sidebar-footer">
        <div class="sidebar-user">
          <div class="user-avatar">{{ userInitial }}</div>
          <div>
            <div class="user-name">{{ userName }}</div>
            <div class="user-role">教师账号</div>
          </div>
        </div>
        <el-button plain size="small" :icon="SwitchButton" @click="logout">退出登录</el-button>
      </div>
    </el-aside>
    <el-main class="main">
      <router-view />
    </el-main>
  </el-container>
</template>

<script setup lang="ts">
import { ChatDotRound, DataBoard, Document, SwitchButton, TrendCharts, User } from '@element-plus/icons-vue'
import { computed } from 'vue'
import { useRoute, useRouter } from 'vue-router'

const route = useRoute()
const router = useRouter()
const isPlainRoute = computed(() => route.path === '/login' || route.path === '/')
const userName = computed(() => {
  try {
    return JSON.parse(localStorage.getItem('eduinsight_user') || '{}').displayName || '教师'
  } catch {
    return '教师'
  }
})
const userInitial = computed(() => userName.value.slice(0, 1).toUpperCase())

function logout() {
  localStorage.removeItem('eduinsight_token')
  localStorage.removeItem('eduinsight_user')
  localStorage.removeItem('eduinsight_last_session_id')
  router.push('/login')
}
</script>
