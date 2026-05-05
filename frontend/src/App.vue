<template>
  <el-container class="app-shell">
    <el-aside class="sidebar" width="236px">
      <div class="brand">
        <div class="brand-mark">E</div>
        <div>
          <div class="brand-name">EduInsight</div>
          <div class="brand-subtitle">智能学情分析</div>
        </div>
      </div>
      <el-menu router :default-active="$route.path" class="nav-menu">
        <el-menu-item index="/">
          <el-icon><DataBoard /></el-icon>
          <span>首页</span>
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
      </el-menu>
    </el-aside>
    <el-main class="main">
      <router-view />
    </el-main>
  </el-container>
</template>

<script setup lang="ts">
import { DataBoard, Document, TrendCharts, User } from '@element-plus/icons-vue'
</script>
