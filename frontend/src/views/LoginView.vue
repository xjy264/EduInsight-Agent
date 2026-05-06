<template>
  <section class="login-page">
    <div class="login-panel">
      <div class="brand-row">
        <div class="brand-mark">E</div>
        <div>
          <div class="brand-name">EduInsight</div>
          <div class="brand-subtitle">智能学情分析与教育辅助 Agent</div>
        </div>
      </div>

      <div class="login-heading">
        <h1>{{ mode === 'login' ? '登录教师工作台' : '创建教师账号' }}</h1>
        <p>会话、成绩查询和录入记录会保存在本地 SQLite 服务中。</p>
      </div>

      <el-tabs v-model="mode" stretch>
        <el-tab-pane label="登录" name="login" />
        <el-tab-pane label="注册" name="register" />
      </el-tabs>

      <el-form :model="form" label-position="top" @submit.prevent>
        <el-form-item label="账号">
          <el-input v-model="form.username" autocomplete="username" />
        </el-form-item>
        <el-form-item label="密码">
          <el-input v-model="form.password" type="password" autocomplete="current-password" show-password />
        </el-form-item>
        <el-form-item v-if="mode === 'register'" label="显示名称">
          <el-input v-model="form.displayName" />
        </el-form-item>
        <el-button class="login-submit" type="primary" :loading="loading" @click="submit">
          {{ mode === 'login' ? '登录' : '注册并登录' }}
        </el-button>
      </el-form>

      <div class="login-meta">
        后端端口 8092，前端优先使用 5763。模型凭证只由后端读取，不在前端保存 API Key。
      </div>
    </div>
  </section>
</template>

<script setup lang="ts">
import { ElMessage } from 'element-plus'
import { reactive, ref } from 'vue'
import { useRouter } from 'vue-router'
import { authApi } from '../api/auth'

const router = useRouter()
const mode = ref<'login' | 'register'>('login')
const loading = ref(false)
const form = reactive({ username: '', password: '', displayName: '' })

async function submit() {
  const username = form.username.trim()
  const password = form.password.trim()
  if (!username || !password) {
    ElMessage.warning('请输入账号和密码')
    return
  }
  loading.value = true
  try {
    const result = mode.value === 'login'
      ? await authApi.login(username, password)
      : await authApi.register(username, password, form.displayName.trim() || username)
    localStorage.setItem('eduinsight_token', result.token)
    localStorage.setItem('eduinsight_user', JSON.stringify(result.user))
    ElMessage.success('登录成功')
    router.push('/')
  } finally {
    loading.value = false
  }
}
</script>
