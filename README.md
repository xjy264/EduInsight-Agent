# EduInsight-Agent

EduInsight 是一个面向教师的智能学情分析与教育辅助 Agent 系统。当前版本以本地演示和单教师使用为目标，提供 AI 助教对话、多会话持久化、学生/考试/成绩基础管理、逐题得分查询与录入、薄弱项分析等能力。

## 技术栈

### 前端

- Vue 3
- TypeScript
- Vite
- Element Plus
- Vue Router
- Pinia
- Axios
- ECharts

### 后端 Agent 服务

- Rust
- Axum
- SQLx
- SQLite
- Tokio
- OpenAI-compatible 模型接口
- claw-code API Provider 作为模型调用底座参考

### 数据库

- SQLite
- 默认数据库文件：`agent/data/eduinsight.db`
- 数据库文件不会提交到 Git，首次启动后端时会自动创建并初始化演示数据。

## 目录结构

```text
EduInsight-Agent/
├── agent/                 # Rust Agent 后端服务
│   ├── Cargo.toml
│   └── src/main.rs
├── frontend/              # Vue 前端
│   ├── package.json
│   └── src/
├── claw-code/             # 本地参考的 claw-code 源码，不提交内部仓库
├── AGENTS.md              # AI 编码 Agent 执行规范
└── README.md
```

## 端口说明

- 前端默认端口：`5763`
- 后端默认端口：`8092`
- 前端代理：`/api -> http://localhost:8092`

## 环境变量

后端会优先读取 Codex 配置中的模型 URL 和 Key，也支持以下环境变量兜底：

```bash
export OPENAI_BASE_URL="你的 OpenAI-compatible URL"
export OPENAI_API_KEY="你的 API Key"
export AGENT_MODEL="gpt-5.4-mini"
```

可选配置：

```bash
export AGENT_PORT=8092
export EDUINSIGHT_DB="data/eduinsight.db"
export OPENAI_WIRE_API="responses"
```

如果没有配置模型凭证，系统仍可演示学生成绩查询、成绩录入预览与分析等本地工具能力；开放式普通对话会提示缺少模型配置。

## 启动方式

### 1. 启动后端

```bash
cd agent
cargo run
```

启动成功后会看到类似输出：

```text
EduInsight Rust Agent listening on http://0.0.0.0:8092
```

### 2. 启动前端

```bash
cd frontend
npm install
npm run dev -- --port 5763
```

浏览器访问：

```text
http://127.0.0.1:5763/
```

如果 `5763` 被占用，可以换一个 5 开头端口，例如：

```bash
npm run dev -- --port 5764
```

## 登录与演示数据

系统支持注册/登录。首次使用时可以在登录页注册一个教师账号，例如：

```text
账号：admin
密码：123456
```

后端首次启动会初始化演示数据，包括：

- 3 个学生
- 1 场“初二数学期中考试”
- 8 道数学试题
- 每个学生的逐题得分

可在 AI 助教中尝试：

```text
查询林一鸣初二数学期中考试成绩
给林一鸣录入初二数学期中考试：1题5分，2题7分，3题6分
分析陈思远初二数学期中考试薄弱知识点
```

## 验证命令

### 后端测试

```bash
cd agent
cargo test
```

### 前端构建

```bash
cd frontend
npm run build
```

## 当前功能

- 教师账号注册与登录
- Agent 多会话列表
- 会话持久化保存
- AI 助教对话入口
- 成绩查询
- 自然语言成绩录入预览
- 成绩录入确认后写入 SQLite
- 学生基础管理
- 考试基础管理
- 学生分析与班级分析基础页面
- ChatGPT / Codex 风格的浅色 Agent 与工作台界面

## 注意事项

- 不要将 API Key、数据库文件、构建产物提交到仓库。
- `agent/data/`、`agent/target/`、`frontend/dist/`、`frontend/node_modules/` 已在 `.gitignore` 中忽略。
- 当前项目偏向本地演示和轻量部署；如需学校级多用户部署，建议后续迁移到 PostgreSQL 并补充权限模型。
