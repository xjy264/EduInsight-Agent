<template>
  <section class="agent-shell">
    <aside class="agent-session-sidebar">
      <div class="agent-session-brand">
        <div class="agent-brand-mark">E</div>
        <div>
          <div class="agent-brand-name">EduInsight</div>
        </div>
      </div>

      <div class="agent-session-scroll">
        <div class="agent-sidebar-actions">
          <button class="agent-sidebar-action" @click="newSession">
            <el-icon><EditPen /></el-icon>
            <span>新对话</span>
          </button>
          <label class="agent-session-search">
            <el-icon><Search /></el-icon>
            <input v-model="sessionKeyword" type="search" placeholder="搜索会话" />
          </label>
          <button class="agent-sidebar-action" @click="goWorkspace">
            <el-icon><DataBoard /></el-icon>
            <span>工作台</span>
          </button>
        </div>

        <div class="session-section-title">
          <span>最近</span>
        </div>

        <div class="session-list">
          <div
            v-for="session in filteredSessions"
            :key="session.id"
            class="session-item"
            :class="{ active: session.id === activeSessionId }"
          >
            <button class="session-main" @click="switchSession(session.id)">
              <span>{{ session.title }}</span>
            </button>
            <el-dropdown
              trigger="click"
              @command="handleSessionCommand(session.id, String($event))"
              @click.stop
            >
              <button class="session-menu-button" aria-label="会话操作" @click.stop>
                <el-icon><MoreFilled /></el-icon>
              </button>
              <template #dropdown>
                <el-dropdown-menu>
                  <el-dropdown-item command="rename" :icon="EditPen">重命名</el-dropdown-item>
                  <el-dropdown-item command="delete" :icon="Delete">删除</el-dropdown-item>
                </el-dropdown-menu>
              </template>
            </el-dropdown>
          </div>
          <div v-if="filteredSessions.length === 0" class="session-empty">暂无匹配会话</div>
        </div>
      </div>

      <div class="agent-account">
        <div class="agent-account-avatar">{{ userInitial }}</div>
        <div class="agent-account-main">
          <div class="agent-account-name">{{ userName }}</div>
          <div class="agent-account-plan">教师账号</div>
        </div>
        <button class="agent-account-logout" title="退出登录" @click="logout">
          <el-icon><SwitchButton /></el-icon>
        </button>
      </div>
    </aside>

    <main class="agent-chat-main">
      <header class="agent-topbar">
        <div>
          <h1 class="agent-title">AI 助教</h1>
        </div>
        <div class="agent-topbar-actions">
          <button class="agent-topbar-button" @click="goWorkspace">
            <el-icon><DataBoard /></el-icon>
            <span>工作台</span>
          </button>
          <button class="agent-topbar-icon" aria-label="更多">
            <el-icon><MoreFilled /></el-icon>
          </button>
        </div>
      </header>

      <div class="agent-chat-body">
        <div ref="messageListRef" class="agent-message-list">
          <div v-if="visibleMessages.length === 0 && !pendingAction && !latestAnalysis" class="agent-empty">
            <h2>今天想了解什么学情？</h2>
            <p>直接提问，或从下面的示例开始。</p>
            <div class="agent-prompt-grid">
              <button @click="useExample('查询林一鸣初二数学期中考试成绩')">
                查询林一鸣初二数学期中考试成绩
              </button>
              <button @click="useExample('给林一鸣录入初二数学期中考试：1题5分，2题7分，3题6分')">
                给林一鸣录入初二数学期中考试：1题5分，2题7分，3题6分
              </button>
              <button @click="useExample('分析陈思远初二数学期中考试薄弱知识点')">
                分析陈思远初二数学期中考试薄弱知识点
              </button>
            </div>
          </div>

          <div v-for="(message, index) in visibleMessages" :key="index" class="message-row" :class="message.role">
            <div class="message-bubble">
              <div class="message-role">{{ message.role === 'user' ? '教师' : 'EduInsight Agent' }}</div>
              <div class="message-content">{{ message.content }}</div>
            </div>
          </div>

          <div v-if="pendingAction" class="confirm-panel">
            <div class="confirm-header">
              <div>
                <strong>成绩录入确认</strong>
                <p>{{ pendingAction.student.name }} · {{ pendingAction.exam.examName }}</p>
              </div>
              <el-tag :type="hasInvalidItems ? 'danger' : 'success'">{{ hasInvalidItems ? '存在异常' : '校验通过' }}</el-tag>
            </div>

            <el-alert
              v-for="warning in pendingAction.warnings"
              :key="warning"
              :title="warning"
              type="warning"
              :closable="false"
              class="confirm-warning"
            />

            <el-table :data="pendingAction.items" size="small" border>
              <el-table-column prop="questionNo" label="题号" width="80" />
              <el-table-column prop="score" label="得分" width="100" />
              <el-table-column prop="fullScore" label="满分" width="100" />
              <el-table-column label="校验">
                <template #default="{ row }">
                  <el-tag :type="row.valid ? 'success' : 'danger'">{{ row.message }}</el-tag>
                </template>
              </el-table-column>
            </el-table>

            <div class="confirm-actions">
              <span>确认后才会写入 SQLite，本卡片不会直接改库。</span>
              <el-button type="primary" :loading="confirming" :disabled="hasInvalidItems" @click="confirmScoreEntry">
                确认录入
              </el-button>
            </div>
          </div>

          <div v-if="latestAnalysis" class="analysis-strip">
            <div>
              <span>总分</span>
              <strong>{{ latestAnalysis.totalScore }} / {{ latestAnalysis.fullScore }}</strong>
            </div>
            <div>
              <span>得分率</span>
              <strong>{{ formatRate(latestAnalysis.scoreRate) }}</strong>
            </div>
            <div>
              <span>薄弱题型</span>
              <strong>{{ names(latestAnalysis.weakQuestionTypes) }}</strong>
            </div>
            <div>
              <span>薄弱知识点</span>
              <strong>{{ names(latestAnalysis.weakKnowledgePoints) }}</strong>
            </div>
          </div>
        </div>

        <div class="agent-composer">
          <button class="composer-plus-button" aria-label="添加">
            <el-icon><Plus /></el-icon>
          </button>
          <el-input
            v-model="input"
            type="textarea"
            :autosize="{ minRows: 2, maxRows: 5 }"
            placeholder="有问题，尽管问"
            @keydown.meta.enter.prevent="send"
            @keydown.ctrl.enter.prevent="send"
          />
          <el-button class="agent-send-button" type="primary" :loading="sending" @click="send">发送</el-button>
        </div>
      </div>
    </main>
  </section>
</template>

<script setup lang="ts">
import { DataBoard, Delete, EditPen, MoreFilled, Plus, Search, SwitchButton } from '@element-plus/icons-vue'
import { ElMessage, ElMessageBox } from 'element-plus'
import { computed, nextTick, onMounted, ref } from 'vue'
import { useRouter } from 'vue-router'
import { agentApi } from '../api/agent'
import type { AgentMessage, AgentSession, Metric, ScoreEntryPreview, StudentAnalysis } from '../api/types'

const router = useRouter()
const input = ref('')
const sending = ref(false)
const confirming = ref(false)
const pendingAction = ref<ScoreEntryPreview | null>(null)
const latestAnalysis = ref<StudentAnalysis | null>(null)
const messageListRef = ref<HTMLElement>()
const sessions = ref<AgentSession[]>([])
const activeSessionId = ref('')
const sessionKeyword = ref('')
const welcomeMessage: AgentMessage = {
  role: 'assistant',
  content: '你好，我是 EduInsight AI 助教。你可以让我查询学生成绩，也可以说“给林一鸣录入初二数学期中考试：1题5分，2题7分”。'
}
const messages = ref<AgentMessage[]>([welcomeMessage])

const hasInvalidItems = computed(() => pendingAction.value?.items.some((item) => !item.valid) ?? false)
const visibleMessages = computed(() => {
  if (messages.value.length === 1 && messages.value[0]?.content === welcomeMessage.content) {
    return []
  }
  return messages.value
})
const filteredSessions = computed(() => {
  const keyword = sessionKeyword.value.trim().toLowerCase()
  if (!keyword) {
    return sessions.value
  }
  return sessions.value.filter((session) => session.title.toLowerCase().includes(keyword))
})
const userName = computed(() => {
  try {
    return JSON.parse(localStorage.getItem('eduinsight_user') || '{}').displayName || '教师'
  } catch {
    return '教师'
  }
})
const userInitial = computed(() => userName.value.slice(0, 1).toUpperCase())

onMounted(async () => {
  await loadSessions()
})

function useExample(text: string) {
  input.value = text
}

function goWorkspace() {
  router.push('/dashboard')
}

function logout() {
  localStorage.removeItem('eduinsight_token')
  localStorage.removeItem('eduinsight_user')
  localStorage.removeItem('eduinsight_last_session_id')
  router.push('/login')
}

async function send() {
  const content = input.value.trim()
  if (!content || sending.value || !activeSessionId.value) {
    return
  }
  input.value = ''
  pendingAction.value = null
  messages.value.push({ role: 'user', content })
  sending.value = true
  await scrollToBottom()
  try {
    const response = await agentApi.chat(activeSessionId.value, content)
    activeSessionId.value = response.sessionId
    localStorage.setItem('eduinsight_last_session_id', response.sessionId)
    messages.value.push({ role: 'assistant', content: response.reply })
    pendingAction.value = response.pendingAction || null
    latestAnalysis.value = pickAnalysis(response.toolResults)
    await loadSessions(response.sessionId)
  } finally {
    sending.value = false
    await scrollToBottom()
  }
}

async function loadSessions(preferredId?: string) {
  sessions.value = await agentApi.sessions()
  if (sessions.value.length === 0) {
    const created = await agentApi.createSession()
    sessions.value = [created]
  }
  const lastId = preferredId || localStorage.getItem('eduinsight_last_session_id') || sessions.value[0]?.id
  const target = sessions.value.find((session) => session.id === lastId) || sessions.value[0]
  if (target) {
    await switchSession(target.id)
  }
}

async function switchSession(sessionId: string) {
  activeSessionId.value = sessionId
  localStorage.setItem('eduinsight_last_session_id', sessionId)
  pendingAction.value = null
  latestAnalysis.value = null
  const persisted = await agentApi.messages(sessionId)
  messages.value = persisted.length > 0 ? persisted : [welcomeMessage]
  await scrollToBottom()
}

async function newSession() {
  const created = await agentApi.createSession()
  sessions.value = [created, ...sessions.value]
  await switchSession(created.id)
}

async function handleSessionCommand(sessionId: string, command: string) {
  if (command === 'rename') {
    await renameSession(sessionId)
  }
  if (command === 'delete') {
    await removeSession(sessionId)
  }
}

async function renameSession(sessionId = activeSessionId.value) {
  const session = sessions.value.find((item) => item.id === sessionId)
  if (!session) {
    return
  }
  const result = await ElMessageBox.prompt('请输入新的会话名称', '重命名会话', {
    inputValue: session.title,
    confirmButtonText: '保存',
    cancelButtonText: '取消'
  })
  const updated = await agentApi.renameSession(session.id, result.value)
  sessions.value = sessions.value.map((item) => item.id === updated.id ? updated : item)
}

async function removeSession(sessionId = activeSessionId.value) {
  if (!sessionId) {
    return
  }
  await ElMessageBox.confirm('确认删除当前会话？删除后不会在列表中显示。', '删除会话')
  await agentApi.deleteSession(sessionId)
  if (activeSessionId.value === sessionId) {
    localStorage.removeItem('eduinsight_last_session_id')
  }
  await loadSessions()
}

async function confirmScoreEntry() {
  if (!pendingAction.value || hasInvalidItems.value) {
    return
  }
  confirming.value = true
  try {
    const response = await agentApi.confirmScoreEntry(pendingAction.value)
    messages.value.push({ role: 'assistant', content: response.reply })
    latestAnalysis.value = response.analysisSummary
    pendingAction.value = null
    ElMessage.success('成绩已写入')
  } finally {
    confirming.value = false
    await scrollToBottom()
  }
}

function pickAnalysis(results: unknown[]): StudentAnalysis | null {
  return (results.find((item) => {
    const value = item as Partial<StudentAnalysis>
    return typeof value?.totalScore === 'number' && typeof value?.scoreRate === 'number'
  }) as StudentAnalysis | undefined) || null
}

function formatRate(value: number) {
  return `${Math.round(value * 10000) / 100}%`
}

function names(items: Metric[]) {
  return items.length ? items.map((item) => item.name).join('、') : '暂无明显薄弱项'
}

async function scrollToBottom() {
  await nextTick()
  if (messageListRef.value) {
    messageListRef.value.scrollTop = messageListRef.value.scrollHeight
  }
}
</script>
