use anyhow::{Context, Result};
use argon2::{
    password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString},
    Argon2,
};
use axum::{
    extract::{Path, State},
    http::{header::AUTHORIZATION, HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::{get, post, put},
    Json, Router,
};
use claw_api::{InputContentBlock, InputMessage, MessageRequest, OutputContentBlock, ProviderClient};
use reqwest::Client;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use rand_core::OsRng;
use sqlx::{
    sqlite::{SqliteConnectOptions, SqlitePoolOptions},
    FromRow, SqlitePool,
};
use std::{env, net::SocketAddr, path::PathBuf, str::FromStr, sync::Arc};
use tower_http::cors::CorsLayer;
use uuid::Uuid;

#[derive(Clone)]
struct AppState {
    db: SqlitePool,
    llm: AgentLlmClient,
}

#[derive(Clone)]
struct AgentLlmClient {
    client: Client,
    base_url: Option<String>,
    api_key: Option<String>,
    model: String,
    wire_api: Option<String>,
}

#[derive(Debug)]
struct AppError {
    status: StatusCode,
    message: String,
}

impl AppError {
    fn bad_request(message: impl Into<String>) -> Self {
        Self {
            status: StatusCode::BAD_REQUEST,
            message: message.into(),
        }
    }

    fn unauthorized(message: impl Into<String>) -> Self {
        Self {
            status: StatusCode::UNAUTHORIZED,
            message: message.into(),
        }
    }

    fn forbidden(message: impl Into<String>) -> Self {
        Self {
            status: StatusCode::FORBIDDEN,
            message: message.into(),
        }
    }

    fn not_found(message: impl Into<String>) -> Self {
        Self {
            status: StatusCode::NOT_FOUND,
            message: message.into(),
        }
    }
}

impl From<anyhow::Error> for AppError {
    fn from(error: anyhow::Error) -> Self {
        Self {
            status: StatusCode::INTERNAL_SERVER_ERROR,
            message: error.to_string(),
        }
    }
}

impl From<sqlx::Error> for AppError {
    fn from(error: sqlx::Error) -> Self {
        Self {
            status: StatusCode::INTERNAL_SERVER_ERROR,
            message: error.to_string(),
        }
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        (
            self.status,
            Json(ApiResponse::<()>::fail(self.message.as_str())),
        )
            .into_response()
    }
}

#[derive(Serialize)]
struct ApiResponse<T: Serialize> {
    success: bool,
    message: String,
    data: Option<T>,
}

impl<T: Serialize> ApiResponse<T> {
    fn ok(data: T) -> Self {
        Self {
            success: true,
            message: "success".to_string(),
            data: Some(data),
        }
    }
}

impl ApiResponse<()> {
    fn fail(message: &str) -> Self {
        Self {
            success: false,
            message: message.to_string(),
            data: None,
        }
    }
}

#[derive(Debug, Serialize, Deserialize, FromRow, Clone)]
#[serde(rename_all = "camelCase")]
struct Student {
    id: i64,
    name: String,
    student_no: String,
    grade: String,
    class_name: String,
    gender: Option<String>,
    remark: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, FromRow, Clone)]
#[serde(rename_all = "camelCase")]
struct Exam {
    id: i64,
    exam_name: String,
    subject: String,
    grade: String,
    class_name: String,
    exam_date: Option<String>,
    description: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, FromRow, Clone)]
#[serde(rename_all = "camelCase")]
struct Question {
    id: i64,
    exam_id: i64,
    question_no: String,
    question_text: String,
    full_score: f64,
    question_type: Option<String>,
    main_knowledge_point: Option<String>,
    secondary_knowledge_points: String,
    ability_dimensions: String,
    difficulty: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, FromRow, Clone)]
#[serde(rename_all = "camelCase")]
struct ScoreRow {
    id: Option<i64>,
    question_id: i64,
    question_no: String,
    question_text: String,
    score: Option<f64>,
    full_score: f64,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
struct Metric {
    name: String,
    score: f64,
    full_score: f64,
    score_rate: f64,
    question_count: usize,
    small_sample: bool,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
struct StudentAnalysis {
    student_id: i64,
    exam_id: i64,
    total_score: f64,
    full_score: f64,
    score_rate: f64,
    data_insufficient: bool,
    message: String,
    question_type_rates: Vec<Metric>,
    knowledge_point_rates: Vec<Metric>,
    weak_question_types: Vec<Metric>,
    weak_knowledge_points: Vec<Metric>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
struct ClassSummary {
    exam_id: i64,
    grade: String,
    class_name: String,
    average_score: f64,
    full_score: f64,
    student_count: usize,
    high_frequency_weak_question_types: Vec<Metric>,
    high_frequency_weak_knowledge_points: Vec<Metric>,
    summary_text: String,
}

#[derive(Debug, Serialize, Deserialize, FromRow, Clone)]
#[serde(rename_all = "camelCase")]
struct LearningReport {
    id: i64,
    student_id: i64,
    exam_id: i64,
    report_type: String,
    report_title: String,
    report_content: String,
    report_data_json: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, FromRow, Clone)]
#[serde(rename_all = "camelCase")]
struct User {
    id: i64,
    username: String,
    password_hash: String,
    display_name: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
struct UserResponse {
    id: i64,
    username: String,
    display_name: String,
}

impl From<&User> for UserResponse {
    fn from(user: &User) -> Self {
        Self {
            id: user.id,
            username: user.username.clone(),
            display_name: user.display_name.clone(),
        }
    }
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct AuthRequest {
    username: String,
    password: String,
    display_name: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct AuthResponse {
    token: String,
    user: UserResponse,
}

#[derive(Debug, Serialize, Deserialize, FromRow, Clone)]
#[serde(rename_all = "camelCase")]
struct AgentSession {
    id: String,
    user_id: i64,
    title: String,
    created_at: String,
    updated_at: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct SessionUpdateRequest {
    title: String,
}

#[derive(Debug, Serialize, Deserialize, FromRow, Clone)]
#[serde(rename_all = "camelCase")]
struct AgentMessage {
    id: Option<i64>,
    session_id: Option<String>,
    user_id: Option<i64>,
    role: String,
    content: String,
    intent: Option<String>,
    metadata_json: Option<String>,
    created_at: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct AgentChatRequest {
    session_id: Option<String>,
    message: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct AgentChatResponse {
    session_id: String,
    reply: String,
    intent: String,
    pending_action: Option<ScoreEntryPreview>,
    candidates: Vec<Value>,
    tool_results: Vec<Value>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
struct ScoreEntryPreview {
    action_type: String,
    student: Student,
    exam: Exam,
    items: Vec<ScoreEntryItem>,
    warnings: Vec<String>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
struct ScoreEntryItem {
    question_id: i64,
    question_no: String,
    score: f64,
    full_score: f64,
    valid: bool,
    message: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ConfirmScoreEntryRequest {
    student_id: i64,
    exam_id: i64,
    scores: Vec<ConfirmScoreItem>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ConfirmScoreItem {
    question_id: i64,
    score: f64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct ConfirmScoreEntryResponse {
    saved_scores: Vec<ScoreRow>,
    analysis_summary: StudentAnalysis,
    reply: String,
}

#[tokio::main]
async fn main() -> Result<()> {
    let db = init_database().await?;
    let state = Arc::new(AppState {
        db,
        llm: AgentLlmClient::from_env(),
    });

    let app = Router::new()
        .route("/api/health", get(health))
        .route("/api/auth/register", post(register))
        .route("/api/auth/login", post(login))
        .route("/api/auth/me", get(me))
        .route("/api/agent/sessions", get(list_agent_sessions).post(create_agent_session))
        .route(
            "/api/agent/sessions/:session_id",
            put(rename_agent_session).delete(delete_agent_session),
        )
        .route(
            "/api/agent/sessions/:session_id/messages",
            get(list_agent_messages),
        )
        .route("/api/agent/chat", post(agent_chat))
        .route(
            "/api/agent/actions/confirm-score-entry",
            post(confirm_score_entry),
        )
        .route("/api/students", get(list_students))
        .route("/api/students/:student_id", get(get_student))
        .route(
            "/api/students/:student_id/reports",
            get(list_student_reports),
        )
        .route("/api/exams", get(list_exams))
        .route("/api/exams/:exam_id/questions", get(list_questions))
        .route(
            "/api/exams/:exam_id/students/:student_id/scores",
            get(list_student_scores),
        )
        .route(
            "/api/analysis/students/:student_id/exams/:exam_id",
            get(student_analysis),
        )
        .route(
            "/api/analysis/exams/:exam_id/class-summary",
            get(class_summary),
        )
        .layer(CorsLayer::permissive())
        .with_state(state);

    let port = env::var("AGENT_PORT")
        .ok()
        .and_then(|value| value.parse::<u16>().ok())
        .unwrap_or(8092);
    let addr = SocketAddr::from(([0, 0, 0, 0], port));
    let listener = tokio::net::TcpListener::bind(addr).await?;
    println!("EduInsight Rust Agent listening on http://{addr}");
    axum::serve(listener, app)
        .with_graceful_shutdown(async {
            let _ = tokio::signal::ctrl_c().await;
        })
        .await?;
    Ok(())
}

async fn init_database() -> Result<SqlitePool> {
    let path = env::var("EDUINSIGHT_DB").unwrap_or_else(|_| "data/eduinsight.db".to_string());
    if let Some(parent) = PathBuf::from(&path).parent() {
        tokio::fs::create_dir_all(parent).await?;
    }
    let database_url = format!("sqlite://{path}");
    let options = SqliteConnectOptions::from_str(&database_url)?.create_if_missing(true);
    let db = SqlitePoolOptions::new()
        .max_connections(5)
        .connect_with(options)
        .await
        .with_context(|| format!("无法连接 SQLite 数据库：{database_url}"))?;
    migrate(&db).await?;
    seed_mock_data(&db).await?;
    Ok(db)
}

async fn migrate(db: &SqlitePool) -> Result<()> {
    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS students (
          id INTEGER PRIMARY KEY AUTOINCREMENT,
          name TEXT NOT NULL,
          student_no TEXT NOT NULL UNIQUE,
          grade TEXT NOT NULL,
          class_name TEXT NOT NULL,
          gender TEXT,
          remark TEXT
        );
        CREATE TABLE IF NOT EXISTS exams (
          id INTEGER PRIMARY KEY AUTOINCREMENT,
          exam_name TEXT NOT NULL,
          subject TEXT NOT NULL,
          grade TEXT NOT NULL,
          class_name TEXT NOT NULL,
          exam_date TEXT,
          description TEXT
        );
        CREATE TABLE IF NOT EXISTS questions (
          id INTEGER PRIMARY KEY AUTOINCREMENT,
          exam_id INTEGER NOT NULL,
          question_no TEXT NOT NULL,
          question_text TEXT NOT NULL,
          full_score REAL NOT NULL,
          question_type TEXT,
          main_knowledge_point TEXT,
          secondary_knowledge_points TEXT NOT NULL DEFAULT '[]',
          ability_dimensions TEXT NOT NULL DEFAULT '[]',
          difficulty TEXT,
          UNIQUE(exam_id, question_no)
        );
        CREATE TABLE IF NOT EXISTS student_scores (
          id INTEGER PRIMARY KEY AUTOINCREMENT,
          student_id INTEGER NOT NULL,
          exam_id INTEGER NOT NULL,
          question_id INTEGER NOT NULL,
          score REAL NOT NULL,
          full_score REAL NOT NULL,
          UNIQUE(student_id, exam_id, question_id),
          CHECK(score >= 0 AND score <= full_score)
        );
        CREATE TABLE IF NOT EXISTS learning_reports (
          id INTEGER PRIMARY KEY AUTOINCREMENT,
          student_id INTEGER NOT NULL,
          exam_id INTEGER NOT NULL,
          report_title TEXT NOT NULL,
          report_content TEXT NOT NULL
        );
        CREATE TABLE IF NOT EXISTS users (
          id INTEGER PRIMARY KEY AUTOINCREMENT,
          username TEXT NOT NULL UNIQUE,
          password_hash TEXT NOT NULL,
          display_name TEXT NOT NULL,
          created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
          updated_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
        );
        CREATE TABLE IF NOT EXISTS auth_tokens (
          token TEXT PRIMARY KEY,
          user_id INTEGER NOT NULL,
          created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
        );
        CREATE TABLE IF NOT EXISTS agent_sessions (
          id TEXT PRIMARY KEY,
          user_id INTEGER NOT NULL,
          title TEXT NOT NULL DEFAULT '新会话',
          updated_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
          deleted_at TEXT,
          created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
        );
        CREATE TABLE IF NOT EXISTS agent_messages (
          id INTEGER PRIMARY KEY AUTOINCREMENT,
          session_id TEXT,
          user_id INTEGER,
          role TEXT NOT NULL,
          content TEXT NOT NULL,
          intent TEXT,
          metadata_json TEXT,
          created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
        );
        "#,
    )
    .execute(db)
    .await?;
    add_column_if_missing(db, "agent_sessions", "user_id", "INTEGER").await?;
    add_column_if_missing(db, "agent_sessions", "title", "TEXT NOT NULL DEFAULT '新会话'").await?;
    add_column_if_missing(db, "agent_sessions", "updated_at", "TEXT").await?;
    add_column_if_missing(db, "agent_sessions", "deleted_at", "TEXT").await?;
    add_column_if_missing(db, "agent_messages", "user_id", "INTEGER").await?;
    add_column_if_missing(db, "agent_messages", "intent", "TEXT").await?;
    add_column_if_missing(db, "agent_messages", "metadata_json", "TEXT").await?;
    Ok(())
}

async fn add_column_if_missing(db: &SqlitePool, table: &str, column: &str, definition: &str) -> Result<()> {
    let pragma = format!("PRAGMA table_info({table})");
    let rows: Vec<(i64, String, String, i64, Option<String>, i64)> = sqlx::query_as(&pragma).fetch_all(db).await?;
    if rows.iter().any(|(_, name, _, _, _, _)| name == column) {
        return Ok(());
    }
    let sql = format!("ALTER TABLE {table} ADD COLUMN {column} {definition}");
    sqlx::query(&sql).execute(db).await?;
    Ok(())
}

async fn seed_mock_data(db: &SqlitePool) -> Result<()> {
    let count: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM students")
        .fetch_one(db)
        .await?;
    if count.0 > 0 {
        return Ok(());
    }
    sqlx::query(
        r#"
        INSERT INTO students (id, name, student_no, grade, class_name, gender, remark) VALUES
        (1, '林一鸣', 'S2026001', '初二', '2班', '男', '演示学生'),
        (2, '周若涵', 'S2026002', '初二', '2班', '女', '演示学生'),
        (3, '陈思远', 'S2026003', '初二', '2班', '男', '演示学生');
        INSERT INTO exams (id, exam_name, subject, grade, class_name, exam_date, description) VALUES
        (1, '初二数学期中考试', '数学', '初二', '2班', '2026-04-20', 'EduInsight Agent 演示考试');
        INSERT INTO questions (id, exam_id, question_no, question_text, full_score, question_type, main_knowledge_point, secondary_knowledge_points, ability_dimensions, difficulty) VALUES
        (1,1,'1','计算：-3 + 8 - 5。',5,'计算题','有理数运算','["整数加减"]','["运算能力"]','简单'),
        (2,1,'2','解方程：2x + 5 = 17。',8,'计算题','一元一次方程','["等式性质"]','["运算能力","推理能力"]','简单'),
        (3,1,'3','已知一次函数 y = 2x - 1，求 x = 3 时的函数值。',8,'填空题','一次函数','["函数值"]','["模型理解","运算能力"]','中等'),
        (4,1,'4','如图，三角形 ABC 中，∠A = 60°，∠B = 50°，求∠C。',8,'解答题','三角形内角和','["角度计算"]','["空间观念","推理能力"]','简单'),
        (5,1,'5','某班数学成绩的平均数为 82 分，中位数为 85 分，请说明这两个统计量的含义。',10,'简答题','数据统计','["平均数","中位数"]','["数据分析","表达能力"]','中等'),
        (6,1,'6','解不等式 3x - 2 > 10，并在数轴上表示解集。',12,'解答题','一元一次不等式','["数轴表示"]','["运算能力","表达能力"]','中等'),
        (7,1,'7','某商店文具盒打八折后售价 24 元，求原价。',12,'应用题','百分数应用','["折扣问题","方程建模"]','["建模能力","运算能力"]','中等'),
        (8,1,'8','已知矩形长为 x+3，宽为 x-1，面积为 45，求 x 的值并说明结果是否符合题意。',17,'综合题','一元二次方程应用','["矩形面积","实际问题检验"]','["建模能力","推理能力","运算能力"]','较难');
        INSERT INTO student_scores (student_id, exam_id, question_id, score, full_score) VALUES
        (1,1,1,5,5),(1,1,2,7,8),(1,1,3,6,8),(1,1,4,8,8),(1,1,5,6,10),(1,1,6,8,12),(1,1,7,7,12),(1,1,8,8,17),
        (2,1,1,5,5),(2,1,2,8,8),(2,1,3,8,8),(2,1,4,7,8),(2,1,5,9,10),(2,1,6,10,12),(2,1,7,9,12),(2,1,8,12,17),
        (3,1,1,4,5),(3,1,2,5,8),(3,1,3,4,8),(3,1,4,6,8),(3,1,5,5,10),(3,1,6,6,12),(3,1,7,4,12),(3,1,8,5,17);
        "#,
    )
    .execute(db)
    .await?;
    Ok(())
}

async fn health() -> Json<ApiResponse<Value>> {
    Json(ApiResponse::ok(json!({"status": "ok"})))
}

async fn register(
    State(state): State<Arc<AppState>>,
    Json(request): Json<AuthRequest>,
) -> Result<Json<ApiResponse<AuthResponse>>, AppError> {
    let username = request.username.trim();
    let password = request.password.trim();
    if username.len() < 3 {
        return Err(AppError::bad_request("账号至少需要 3 个字符"));
    }
    if password.len() < 6 {
        return Err(AppError::bad_request("密码至少需要 6 个字符"));
    }
    let display_name = request
        .display_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .unwrap_or(username);
    let password_hash = hash_password(password)?;
    let result = sqlx::query(
        r#"
        INSERT INTO users (username, password_hash, display_name)
        VALUES (?, ?, ?)
        "#,
    )
    .bind(username)
    .bind(password_hash)
    .bind(display_name)
    .execute(&state.db)
    .await
    .map_err(|error| {
        if matches!(error, sqlx::Error::Database(ref db_error) if db_error.is_unique_violation()) {
            AppError::bad_request("账号已存在")
        } else {
            AppError::from(error)
        }
    })?;
    let user = User {
        id: result.last_insert_rowid(),
        username: username.to_string(),
        password_hash: String::new(),
        display_name: display_name.to_string(),
    };
    let token = create_auth_token(&state.db, user.id).await?;
    Ok(Json(ApiResponse::ok(AuthResponse {
        token,
        user: UserResponse::from(&user),
    })))
}

async fn login(
    State(state): State<Arc<AppState>>,
    Json(request): Json<AuthRequest>,
) -> Result<Json<ApiResponse<AuthResponse>>, AppError> {
    let user = fetch_user_by_username(&state.db, request.username.trim())
        .await?
        .ok_or_else(|| AppError::unauthorized("账号或密码错误"))?;
    if !verify_password(request.password.trim(), &user.password_hash) {
        return Err(AppError::unauthorized("账号或密码错误"));
    }
    let token = create_auth_token(&state.db, user.id).await?;
    Ok(Json(ApiResponse::ok(AuthResponse {
        token,
        user: UserResponse::from(&user),
    })))
}

async fn me(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
) -> Result<Json<ApiResponse<UserResponse>>, AppError> {
    let user = require_user(&state.db, &headers).await?;
    Ok(Json(ApiResponse::ok(UserResponse::from(&user))))
}

async fn list_agent_sessions(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
) -> Result<Json<ApiResponse<Vec<AgentSession>>>, AppError> {
    let user = require_user(&state.db, &headers).await?;
    Ok(Json(ApiResponse::ok(fetch_agent_sessions(&state.db, user.id).await?)))
}

async fn create_agent_session(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
) -> Result<Json<ApiResponse<AgentSession>>, AppError> {
    let user = require_user(&state.db, &headers).await?;
    Ok(Json(ApiResponse::ok(
        create_session(&state.db, user.id, "新会话").await?,
    )))
}

async fn rename_agent_session(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Path(session_id): Path<String>,
    Json(request): Json<SessionUpdateRequest>,
) -> Result<Json<ApiResponse<AgentSession>>, AppError> {
    let user = require_user(&state.db, &headers).await?;
    let title = request.title.trim();
    if title.is_empty() {
        return Err(AppError::bad_request("会话标题不能为空"));
    }
    sqlx::query(
        r#"
        UPDATE agent_sessions
        SET title = ?, updated_at = CURRENT_TIMESTAMP
        WHERE id = ? AND user_id = ? AND deleted_at IS NULL
        "#,
    )
    .bind(title)
    .bind(&session_id)
    .bind(user.id)
    .execute(&state.db)
    .await?;
    let session = fetch_agent_session(&state.db, user.id, &session_id).await?;
    Ok(Json(ApiResponse::ok(session)))
}

async fn delete_agent_session(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Path(session_id): Path<String>,
) -> Result<Json<ApiResponse<()>>, AppError> {
    let user = require_user(&state.db, &headers).await?;
    let result = sqlx::query(
        r#"
        UPDATE agent_sessions
        SET deleted_at = CURRENT_TIMESTAMP, updated_at = CURRENT_TIMESTAMP
        WHERE id = ? AND user_id = ? AND deleted_at IS NULL
        "#,
    )
    .bind(session_id)
    .bind(user.id)
    .execute(&state.db)
    .await?;
    if result.rows_affected() == 0 {
        return Err(AppError::forbidden("无权操作该会话或会话不存在"));
    }
    Ok(Json(ApiResponse::ok(())))
}

async fn list_agent_messages(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Path(session_id): Path<String>,
) -> Result<Json<ApiResponse<Vec<AgentMessage>>>, AppError> {
    let user = require_user(&state.db, &headers).await?;
    let _ = fetch_agent_session(&state.db, user.id, &session_id).await?;
    Ok(Json(ApiResponse::ok(
        fetch_agent_messages(&state.db, user.id, &session_id).await?,
    )))
}

async fn list_students(State(state): State<Arc<AppState>>) -> Result<Json<ApiResponse<Vec<Student>>>, AppError> {
    Ok(Json(ApiResponse::ok(fetch_students(&state.db).await?)))
}

async fn get_student(
    State(state): State<Arc<AppState>>,
    Path(student_id): Path<i64>,
) -> Result<Json<ApiResponse<Student>>, AppError> {
    Ok(Json(ApiResponse::ok(
        fetch_student(&state.db, student_id).await?,
    )))
}

async fn list_student_reports(
    State(state): State<Arc<AppState>>,
    Path(student_id): Path<i64>,
) -> Result<Json<ApiResponse<Vec<LearningReport>>>, AppError> {
    let _ = fetch_student(&state.db, student_id).await?;
    Ok(Json(ApiResponse::ok(
        fetch_learning_reports_by_student(&state.db, student_id).await?,
    )))
}

async fn list_exams(State(state): State<Arc<AppState>>) -> Result<Json<ApiResponse<Vec<Exam>>>, AppError> {
    Ok(Json(ApiResponse::ok(fetch_exams(&state.db).await?)))
}

async fn list_questions(
    State(state): State<Arc<AppState>>,
    Path(exam_id): Path<i64>,
) -> Result<Json<ApiResponse<Vec<Question>>>, AppError> {
    Ok(Json(ApiResponse::ok(fetch_questions(&state.db, exam_id).await?)))
}

async fn list_student_scores(
    State(state): State<Arc<AppState>>,
    Path((exam_id, student_id)): Path<(i64, i64)>,
) -> Result<Json<ApiResponse<Vec<ScoreRow>>>, AppError> {
    Ok(Json(ApiResponse::ok(
        fetch_scores(&state.db, student_id, exam_id).await?,
    )))
}

async fn student_analysis(
    State(state): State<Arc<AppState>>,
    Path((student_id, exam_id)): Path<(i64, i64)>,
) -> Result<Json<ApiResponse<StudentAnalysis>>, AppError> {
    Ok(Json(ApiResponse::ok(
        analyze_student_exam(&state.db, student_id, exam_id).await?,
    )))
}

async fn class_summary(
    State(state): State<Arc<AppState>>,
    Path(exam_id): Path<i64>,
) -> Result<Json<ApiResponse<ClassSummary>>, AppError> {
    Ok(Json(ApiResponse::ok(
        analyze_class_exam(&state.db, exam_id).await?,
    )))
}

async fn agent_chat(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Json(request): Json<AgentChatRequest>,
) -> Result<Json<ApiResponse<AgentChatResponse>>, AppError> {
    let user = require_user(&state.db, &headers).await?;
    let response = handle_agent_message(&state, &user, &request).await?;
    Ok(Json(ApiResponse::ok(response)))
}

async fn confirm_score_entry(
    State(state): State<Arc<AppState>>,
    Json(request): Json<ConfirmScoreEntryRequest>,
) -> Result<Json<ApiResponse<ConfirmScoreEntryResponse>>, AppError> {
    let saved_scores = save_scores(&state.db, &request).await?;
    let analysis_summary = analyze_student_exam(&state.db, request.student_id, request.exam_id).await?;
    Ok(Json(ApiResponse::ok(ConfirmScoreEntryResponse {
        saved_scores,
        analysis_summary,
        reply: "成绩已确认录入，学生分析结果已更新。".to_string(),
    })))
}

async fn handle_agent_message(
    state: &AppState,
    user: &User,
    request: &AgentChatRequest,
) -> Result<AgentChatResponse, AppError> {
    let message = request.message.trim();
    if message.is_empty() {
        return Err(AppError::bad_request("消息不能为空"));
    }
    let session = match &request.session_id {
        Some(session_id) => fetch_agent_session(&state.db, user.id, session_id).await?,
        None => create_session(&state.db, user.id, &default_session_title(message)).await?,
    };
    if session.title == "新会话" {
        update_session_title_if_default(&state.db, user.id, &session.id, message).await?;
    }
    insert_agent_message(&state.db, user.id, &session.id, "user", message, None, None).await?;
    if let Some(preview) = try_preview_score_entry(&state.db, message).await? {
        let reply = format!(
            "我已解析出 {} 的 {} 逐题得分，请核对后点击确认录入。",
            preview.student.name, preview.exam.exam_name
        );
        insert_agent_message(
            &state.db,
            user.id,
            &session.id,
            "assistant",
            &reply,
            Some("PREVIEW_SCORE_ENTRY"),
            Some(json!({"pendingAction": preview.clone()})),
        )
        .await?;
        return Ok(AgentChatResponse {
            session_id: session.id,
            reply,
            intent: "PREVIEW_SCORE_ENTRY".to_string(),
            pending_action: Some(preview),
            candidates: vec![],
            tool_results: vec![],
        });
    }
    if looks_like_score_query(message) {
        let (student, exam) = resolve_student_exam(&state.db, message).await?;
        let analysis = analyze_student_exam(&state.db, student.id, exam.id).await?;
        let reply = render_score_reply(&student, &exam, &analysis);
        insert_agent_message(
            &state.db,
            user.id,
            &session.id,
            "assistant",
            &reply,
            Some("QUERY_SCORE"),
            Some(json!({"toolResults": [analysis.clone()]})),
        )
        .await?;
        return Ok(AgentChatResponse {
            session_id: session.id,
            reply,
            intent: "QUERY_SCORE".to_string(),
            pending_action: None,
            candidates: vec![],
            tool_results: vec![json!(analysis)],
        });
    }
    let history = fetch_recent_agent_messages(&state.db, user.id, &session.id, 12).await?;
    let reply = state.llm.chat(message, Some(&history)).await?;
    insert_agent_message(
        &state.db,
        user.id,
        &session.id,
        "assistant",
        &reply,
        Some("CHAT"),
        None,
    )
    .await?;
    Ok(AgentChatResponse {
        session_id: session.id,
        reply,
        intent: "CHAT".to_string(),
        pending_action: None,
        candidates: vec![],
        tool_results: vec![],
    })
}

fn looks_like_score_query(message: &str) -> bool {
    message.contains("成绩") || message.contains("得分") || message.contains("薄弱") || message.contains("分析")
}

async fn try_preview_score_entry(db: &SqlitePool, message: &str) -> Result<Option<ScoreEntryPreview>, AppError> {
    if !(message.contains("录入") || message.contains("记录") || message.contains("保存")) {
        return Ok(None);
    }
    let (student, exam) = resolve_student_exam(db, message).await?;
    let questions = fetch_questions(db, exam.id).await?;
    let mut items = Vec::new();
    let mut warnings = Vec::new();
    for (question_no, score) in parse_scores_from_text(message) {
        match questions.iter().find(|question| question.question_no == question_no) {
            Some(question) => {
                let valid = score >= 0.0 && score <= question.full_score;
                items.push(ScoreEntryItem {
                    question_id: question.id,
                    question_no,
                    score,
                    full_score: question.full_score,
                    valid,
                    message: if valid {
                        "校验通过".to_string()
                    } else {
                        "得分不能小于 0 或超过满分".to_string()
                    },
                });
            }
            None => warnings.push(format!("未找到第 {question_no} 题，已跳过。")),
        }
    }
    if items.is_empty() {
        return Err(AppError::bad_request("没有识别到可录入的题号和分数，请按“1题5分，2题7分”的格式输入"));
    }
    Ok(Some(ScoreEntryPreview {
        action_type: "SCORE_ENTRY".to_string(),
        student,
        exam,
        items,
        warnings,
    }))
}

fn parse_scores_from_text(message: &str) -> Vec<(String, f64)> {
    let mut pairs = Vec::new();
    let normalized = message
        .replace('，', ",")
        .replace('；', ",")
        .replace(';', ",")
        .replace('：', ":");
    for segment in normalized.split(',') {
        let digits: Vec<&str> = segment
            .split(|ch: char| !ch.is_ascii_digit() && ch != '.')
            .filter(|part| !part.is_empty())
            .collect();
        if digits.len() >= 2 && (segment.contains('题') || segment.contains("第")) {
            if let Ok(score) = digits[1].parse::<f64>() {
                pairs.push((digits[0].to_string(), score));
            }
        }
    }
    pairs
}

async fn resolve_student_exam(db: &SqlitePool, message: &str) -> Result<(Student, Exam), AppError> {
    let students = fetch_students(db).await?;
    let exams = fetch_exams(db).await?;
    let student_matches: Vec<Student> = students
        .into_iter()
        .filter(|student| message.contains(&student.name) || message.contains(&student.student_no))
        .collect();
    let exam_matches: Vec<Exam> = exams
        .into_iter()
        .filter(|exam| message.contains(&exam.exam_name) || message.contains(&exam.subject))
        .collect();
    if student_matches.len() != 1 {
        return Err(AppError::bad_request("学生匹配不唯一或未找到，请输入学生姓名或学号"));
    }
    if exam_matches.len() != 1 {
        return Err(AppError::bad_request("考试匹配不唯一或未找到，请输入完整考试名称"));
    }
    Ok((student_matches[0].clone(), exam_matches[0].clone()))
}

async fn fetch_students(db: &SqlitePool) -> Result<Vec<Student>> {
    sqlx::query_as::<_, Student>(
        "SELECT id, name, student_no, grade, class_name, gender, remark FROM students ORDER BY id",
    )
    .fetch_all(db)
    .await
    .map_err(Into::into)
}

async fn fetch_student(db: &SqlitePool, student_id: i64) -> Result<Student, AppError> {
    sqlx::query_as::<_, Student>(
        "SELECT id, name, student_no, grade, class_name, gender, remark FROM students WHERE id = ?",
    )
    .bind(student_id)
    .fetch_optional(db)
    .await?
    .ok_or_else(|| AppError::not_found("学生不存在"))
}

async fn fetch_learning_reports_by_student(
    db: &SqlitePool,
    student_id: i64,
) -> Result<Vec<LearningReport>, AppError> {
    sqlx::query_as::<_, LearningReport>(
        r#"
        SELECT
          id,
          student_id,
          exam_id,
          'student' AS report_type,
          report_title,
          report_content,
          NULL AS report_data_json
        FROM learning_reports
        WHERE student_id = ?
        ORDER BY id DESC
        "#,
    )
    .bind(student_id)
    .fetch_all(db)
    .await
    .map_err(AppError::from)
}

fn hash_password(password: &str) -> Result<String, AppError> {
    let salt = SaltString::generate(&mut OsRng);
    Argon2::default()
        .hash_password(password.as_bytes(), &salt)
        .map(|hash| hash.to_string())
        .map_err(|error| AppError::bad_request(format!("密码哈希失败：{error}")))
}

fn verify_password(password: &str, password_hash: &str) -> bool {
    let Ok(parsed_hash) = PasswordHash::new(password_hash) else {
        return false;
    };
    Argon2::default()
        .verify_password(password.as_bytes(), &parsed_hash)
        .is_ok()
}

fn bearer_token(headers: &HeaderMap) -> Result<String, AppError> {
    let value = headers
        .get(AUTHORIZATION)
        .and_then(|value| value.to_str().ok())
        .ok_or_else(|| AppError::unauthorized("请先登录"))?;
    value
        .strip_prefix("Bearer ")
        .map(ToString::to_string)
        .filter(|token| !token.trim().is_empty())
        .ok_or_else(|| AppError::unauthorized("登录状态无效"))
}

async fn require_user(db: &SqlitePool, headers: &HeaderMap) -> Result<User, AppError> {
    let token = bearer_token(headers)?;
    sqlx::query_as::<_, User>(
        r#"
        SELECT u.id, u.username, u.password_hash, u.display_name
        FROM auth_tokens t
        JOIN users u ON u.id = t.user_id
        WHERE t.token = ?
        "#,
    )
    .bind(token)
    .fetch_optional(db)
    .await?
    .ok_or_else(|| AppError::unauthorized("登录状态已失效"))
}

async fn fetch_user_by_username(db: &SqlitePool, username: &str) -> Result<Option<User>, AppError> {
    sqlx::query_as::<_, User>(
        "SELECT id, username, password_hash, display_name FROM users WHERE username = ?",
    )
    .bind(username)
    .fetch_optional(db)
    .await
    .map_err(Into::into)
}

async fn create_auth_token(db: &SqlitePool, user_id: i64) -> Result<String, AppError> {
    let token = Uuid::new_v4().to_string();
    sqlx::query("INSERT INTO auth_tokens (token, user_id) VALUES (?, ?)")
        .bind(&token)
        .bind(user_id)
        .execute(db)
        .await?;
    Ok(token)
}

async fn fetch_agent_sessions(db: &SqlitePool, user_id: i64) -> Result<Vec<AgentSession>, AppError> {
    sqlx::query_as::<_, AgentSession>(
        r#"
        SELECT id, user_id, title, created_at, COALESCE(updated_at, created_at) AS updated_at
        FROM agent_sessions
        WHERE user_id = ? AND deleted_at IS NULL
        ORDER BY COALESCE(updated_at, created_at) DESC
        "#,
    )
    .bind(user_id)
    .fetch_all(db)
    .await
    .map_err(Into::into)
}

async fn fetch_agent_session(db: &SqlitePool, user_id: i64, session_id: &str) -> Result<AgentSession, AppError> {
    sqlx::query_as::<_, AgentSession>(
        r#"
        SELECT id, user_id, title, created_at, COALESCE(updated_at, created_at) AS updated_at
        FROM agent_sessions
        WHERE id = ? AND user_id = ? AND deleted_at IS NULL
        "#,
    )
    .bind(session_id)
    .bind(user_id)
    .fetch_optional(db)
    .await?
    .ok_or_else(|| AppError::forbidden("无权访问该会话或会话不存在"))
}

async fn create_session(db: &SqlitePool, user_id: i64, title: &str) -> Result<AgentSession, AppError> {
    let id = Uuid::new_v4().to_string();
    let title = title.trim();
    let title = if title.is_empty() { "新会话" } else { title };
    sqlx::query(
        r#"
        INSERT INTO agent_sessions (id, user_id, title, updated_at)
        VALUES (?, ?, ?, CURRENT_TIMESTAMP)
        "#,
    )
    .bind(&id)
    .bind(user_id)
    .bind(title)
    .execute(db)
    .await?;
    fetch_agent_session(db, user_id, &id).await
}

async fn update_session_title_if_default(
    db: &SqlitePool,
    user_id: i64,
    session_id: &str,
    first_message: &str,
) -> Result<(), AppError> {
    let title = default_session_title(first_message);
    sqlx::query(
        r#"
        UPDATE agent_sessions
        SET title = ?, updated_at = CURRENT_TIMESTAMP
        WHERE id = ? AND user_id = ? AND title = '新会话'
        "#,
    )
    .bind(title)
    .bind(session_id)
    .bind(user_id)
    .execute(db)
    .await?;
    Ok(())
}

fn default_session_title(message: &str) -> String {
    let trimmed = message.trim();
    let title: String = trimmed.chars().take(20).collect();
    if title.is_empty() {
        "新会话".to_string()
    } else {
        title
    }
}

async fn insert_agent_message(
    db: &SqlitePool,
    user_id: i64,
    session_id: &str,
    role: &str,
    content: &str,
    intent: Option<&str>,
    metadata: Option<Value>,
) -> Result<(), AppError> {
    sqlx::query(
        r#"
        INSERT INTO agent_messages (session_id, user_id, role, content, intent, metadata_json)
        VALUES (?, ?, ?, ?, ?, ?)
        "#,
    )
    .bind(session_id)
    .bind(user_id)
    .bind(role)
    .bind(content)
    .bind(intent)
    .bind(metadata.map(|value| value.to_string()))
    .execute(db)
    .await?;
    sqlx::query(
        "UPDATE agent_sessions SET updated_at = CURRENT_TIMESTAMP WHERE id = ? AND user_id = ?",
    )
    .bind(session_id)
    .bind(user_id)
    .execute(db)
    .await?;
    Ok(())
}

async fn fetch_agent_messages(db: &SqlitePool, user_id: i64, session_id: &str) -> Result<Vec<AgentMessage>, AppError> {
    sqlx::query_as::<_, AgentMessage>(
        r#"
        SELECT id, session_id, user_id, role, content, intent, metadata_json, created_at
        FROM agent_messages
        WHERE user_id = ? AND session_id = ?
        ORDER BY id
        "#,
    )
    .bind(user_id)
    .bind(session_id)
    .fetch_all(db)
    .await
    .map_err(Into::into)
}

async fn fetch_recent_agent_messages(
    db: &SqlitePool,
    user_id: i64,
    session_id: &str,
    limit: i64,
) -> Result<Vec<AgentMessage>, AppError> {
    let mut messages = sqlx::query_as::<_, AgentMessage>(
        r#"
        SELECT id, session_id, user_id, role, content, intent, metadata_json, created_at
        FROM agent_messages
        WHERE user_id = ? AND session_id = ? AND role IN ('user', 'assistant')
        ORDER BY id DESC
        LIMIT ?
        "#,
    )
    .bind(user_id)
    .bind(session_id)
    .bind(limit)
    .fetch_all(db)
    .await?;
    messages.reverse();
    Ok(messages)
}

async fn fetch_exams(db: &SqlitePool) -> Result<Vec<Exam>> {
    sqlx::query_as::<_, Exam>(
        "SELECT id, exam_name, subject, grade, class_name, exam_date, description FROM exams ORDER BY id DESC",
    )
    .fetch_all(db)
    .await
    .map_err(Into::into)
}

async fn fetch_exam(db: &SqlitePool, exam_id: i64) -> Result<Exam, AppError> {
    sqlx::query_as::<_, Exam>(
        "SELECT id, exam_name, subject, grade, class_name, exam_date, description FROM exams WHERE id = ?",
    )
    .bind(exam_id)
    .fetch_optional(db)
    .await?
    .ok_or_else(|| AppError::bad_request("考试不存在"))
}

async fn fetch_questions(db: &SqlitePool, exam_id: i64) -> Result<Vec<Question>> {
    sqlx::query_as::<_, Question>(
        r#"
        SELECT id, exam_id, question_no, question_text, full_score, question_type,
               main_knowledge_point, secondary_knowledge_points, ability_dimensions, difficulty
        FROM questions
        WHERE exam_id = ?
        ORDER BY CAST(question_no AS INTEGER), question_no
        "#,
    )
    .bind(exam_id)
    .fetch_all(db)
    .await
    .map_err(Into::into)
}

async fn fetch_scores(db: &SqlitePool, student_id: i64, exam_id: i64) -> Result<Vec<ScoreRow>> {
    sqlx::query_as::<_, ScoreRow>(
        r#"
        SELECT s.id, q.id AS question_id, q.question_no, q.question_text, s.score, q.full_score
        FROM questions q
        LEFT JOIN student_scores s
          ON s.question_id = q.id AND s.student_id = ? AND s.exam_id = ?
        WHERE q.exam_id = ?
        ORDER BY CAST(q.question_no AS INTEGER), q.question_no
        "#,
    )
    .bind(student_id)
    .bind(exam_id)
    .bind(exam_id)
    .fetch_all(db)
    .await
    .map_err(Into::into)
}

async fn save_scores(db: &SqlitePool, request: &ConfirmScoreEntryRequest) -> Result<Vec<ScoreRow>, AppError> {
    for item in &request.scores {
        let question: Question = sqlx::query_as::<_, Question>(
            r#"
            SELECT id, exam_id, question_no, question_text, full_score, question_type,
                   main_knowledge_point, secondary_knowledge_points, ability_dimensions, difficulty
            FROM questions WHERE id = ? AND exam_id = ?
            "#,
        )
        .bind(item.question_id)
        .bind(request.exam_id)
        .fetch_optional(db)
        .await?
        .ok_or_else(|| AppError::bad_request("题目不存在或不属于当前考试"))?;
        if item.score < 0.0 || item.score > question.full_score {
            return Err(AppError::bad_request(format!(
                "第 {} 题得分必须在 0 到 {} 之间",
                question.question_no, question.full_score
            )));
        }
        sqlx::query(
            r#"
            INSERT INTO student_scores (student_id, exam_id, question_id, score, full_score)
            VALUES (?, ?, ?, ?, ?)
            ON CONFLICT(student_id, exam_id, question_id)
            DO UPDATE SET score = excluded.score, full_score = excluded.full_score
            "#,
        )
        .bind(request.student_id)
        .bind(request.exam_id)
        .bind(item.question_id)
        .bind(item.score)
        .bind(question.full_score)
        .execute(db)
        .await?;
    }
    Ok(fetch_scores(db, request.student_id, request.exam_id).await?)
}

async fn analyze_student_exam(db: &SqlitePool, student_id: i64, exam_id: i64) -> Result<StudentAnalysis> {
    let questions = fetch_questions(db, exam_id).await?;
    let scores = fetch_scores(db, student_id, exam_id).await?;
    let total_score: f64 = scores.iter().filter_map(|score| score.score).sum();
    let full_score: f64 = questions.iter().map(|question| question.full_score).sum();
    let score_rate = rate(total_score, full_score);
    let data_insufficient = scores.iter().all(|score| score.score.is_none());
    if data_insufficient {
        return Ok(StudentAnalysis {
            student_id,
            exam_id,
            total_score,
            full_score,
            score_rate,
            data_insufficient,
            message: "该学生暂无逐题得分，无法生成题型级或知识点级薄弱项结论。".to_string(),
            question_type_rates: vec![],
            knowledge_point_rates: vec![],
            weak_question_types: vec![],
            weak_knowledge_points: vec![],
        });
    }
    let question_type_rates = build_type_metrics(&questions, &scores);
    let knowledge_point_rates = build_knowledge_metrics(&questions, &scores);
    let weak_question_types = find_weak(&question_type_rates, score_rate);
    let weak_knowledge_points = find_weak(&knowledge_point_rates, score_rate);
    Ok(StudentAnalysis {
        student_id,
        exam_id,
        total_score,
        full_score,
        score_rate,
        data_insufficient,
        message: "分析完成".to_string(),
        question_type_rates,
        knowledge_point_rates,
        weak_question_types,
        weak_knowledge_points,
    })
}

async fn analyze_class_exam(db: &SqlitePool, exam_id: i64) -> Result<ClassSummary, AppError> {
    let exam = fetch_exam(db, exam_id).await?;
    let students: Vec<Student> = fetch_students(db)
        .await?
        .into_iter()
        .filter(|student| student.grade == exam.grade && student.class_name == exam.class_name)
        .collect();
    let questions = fetch_questions(db, exam_id).await?;
    let full_score: f64 = questions.iter().map(|question| question.full_score).sum();
    let mut analyses = Vec::new();
    for student in &students {
        let analysis = analyze_student_exam(db, student.id, exam_id).await?;
        if !analysis.data_insufficient {
            analyses.push(analysis);
        }
    }
    let student_count = analyses.len();
    let average_score = if student_count == 0 {
        0.0
    } else {
        let total: f64 = analyses.iter().map(|analysis| analysis.total_score).sum();
        (total / student_count as f64 * 10.0).round() / 10.0
    };
    let high_frequency_weak_question_types = aggregate_weak_metrics(
        analyses.iter().flat_map(|analysis| analysis.weak_question_types.iter()),
        student_count,
    );
    let high_frequency_weak_knowledge_points = aggregate_weak_metrics(
        analyses.iter().flat_map(|analysis| analysis.weak_knowledge_points.iter()),
        student_count,
    );
    let summary_text = if student_count == 0 {
        "当前考试暂无可用于班级分析的逐题得分。".to_string()
    } else {
        format!(
            "{}{} 在 {} 中共纳入 {} 名学生，平均分 {:.1}/{:.1}。高频薄弱题型为：{}；高频薄弱知识点为：{}。",
            exam.grade,
            exam.class_name,
            exam.exam_name,
            student_count,
            average_score,
            full_score,
            names(&high_frequency_weak_question_types),
            names(&high_frequency_weak_knowledge_points)
        )
    };
    Ok(ClassSummary {
        exam_id,
        grade: exam.grade,
        class_name: exam.class_name,
        average_score,
        full_score,
        student_count,
        high_frequency_weak_question_types,
        high_frequency_weak_knowledge_points,
        summary_text,
    })
}

fn build_type_metrics(questions: &[Question], scores: &[ScoreRow]) -> Vec<Metric> {
    let mut map = std::collections::BTreeMap::<String, (f64, f64, usize)>::new();
    for question in questions {
        let Some(question_type) = question.question_type.clone() else { continue };
        let Some(score) = scores.iter().find(|item| item.question_id == question.id).and_then(|item| item.score) else { continue };
        let entry = map.entry(question_type).or_insert((0.0, 0.0, 0));
        entry.0 += score;
        entry.1 += question.full_score;
        entry.2 += 1;
    }
    metrics_from_map(map)
}

fn build_knowledge_metrics(questions: &[Question], scores: &[ScoreRow]) -> Vec<Metric> {
    let mut map = std::collections::BTreeMap::<String, (f64, f64, usize)>::new();
    for question in questions {
        let Some(score) = scores.iter().find(|item| item.question_id == question.id).and_then(|item| item.score) else { continue };
        let mut points = Vec::new();
        if let Some(point) = &question.main_knowledge_point {
            if !point.is_empty() {
                points.push(point.clone());
            }
        }
        if let Ok(extra) = serde_json::from_str::<Vec<String>>(&question.secondary_knowledge_points) {
            points.extend(extra);
        }
        points.sort();
        points.dedup();
        for point in points {
            let entry = map.entry(point).or_insert((0.0, 0.0, 0));
            entry.0 += score;
            entry.1 += question.full_score;
            entry.2 += 1;
        }
    }
    metrics_from_map(map)
}

fn metrics_from_map(map: std::collections::BTreeMap<String, (f64, f64, usize)>) -> Vec<Metric> {
    let mut metrics: Vec<Metric> = map
        .into_iter()
        .map(|(name, (score, full_score, count))| Metric {
            name,
            score,
            full_score,
            score_rate: rate(score, full_score),
            question_count: count,
            small_sample: count == 1,
        })
        .collect();
    metrics.sort_by(|a, b| a.score_rate.total_cmp(&b.score_rate));
    metrics
}

fn find_weak(metrics: &[Metric], score_rate: f64) -> Vec<Metric> {
    metrics
        .iter()
        .filter(|metric| metric.score_rate < score_rate)
        .take(3)
        .cloned()
        .collect()
}

fn aggregate_weak_metrics<'a>(items: impl Iterator<Item = &'a Metric>, student_count: usize) -> Vec<Metric> {
    let mut map = std::collections::BTreeMap::<String, usize>::new();
    for item in items {
        *map.entry(item.name.clone()).or_insert(0) += 1;
    }
    let mut metrics: Vec<Metric> = map
        .into_iter()
        .map(|(name, count)| Metric {
            name,
            score: count as f64,
            full_score: student_count as f64,
            score_rate: rate(count as f64, student_count as f64),
            question_count: count,
            small_sample: false,
        })
        .collect();
    metrics.sort_by(|a, b| b.score_rate.total_cmp(&a.score_rate));
    metrics.truncate(3);
    metrics
}

fn rate(score: f64, full_score: f64) -> f64 {
    if full_score <= 0.0 {
        0.0
    } else {
        ((score / full_score) * 10000.0).round() / 10000.0
    }
}

fn render_score_reply(student: &Student, exam: &Exam, analysis: &StudentAnalysis) -> String {
    if analysis.data_insufficient {
        return format!("{} 在 {} 暂无逐题得分，无法生成薄弱项结论。", student.name, exam.exam_name);
    }
    let weak_types = names(&analysis.weak_question_types);
    let weak_points = names(&analysis.weak_knowledge_points);
    format!(
        "{} 在 {} 的总分为 {:.1}/{:.1}，得分率 {:.2}%。薄弱题型：{}。薄弱知识点：{}。",
        student.name,
        exam.exam_name,
        analysis.total_score,
        analysis.full_score,
        analysis.score_rate * 100.0,
        weak_types,
        weak_points
    )
}

fn names(metrics: &[Metric]) -> String {
    if metrics.is_empty() {
        "暂无明显薄弱项".to_string()
    } else {
        metrics.iter().map(|metric| metric.name.clone()).collect::<Vec<_>>().join("、")
    }
}

impl AgentLlmClient {
    fn from_env() -> Self {
        let codex = CodexModelConfig::load();
        Self {
            client: Client::new(),
            base_url: codex.base_url.clone().or_else(|| env::var("OPENAI_BASE_URL")
                .ok()
                .filter(|value| !value.is_empty())),
            api_key: codex.api_key.or_else(|| env::var("OPENAI_API_KEY")
                .ok()
                .filter(|value| !value.is_empty())),
            model: env::var("AGENT_MODEL").unwrap_or_else(|_| "gpt-5.4-mini".to_string()),
            wire_api: codex.wire_api.or_else(|| env::var("OPENAI_WIRE_API")
                .ok()
                .filter(|value| !value.is_empty())),
        }
    }

    async fn chat(&self, message: &str, history: Option<&[AgentMessage]>) -> Result<String, AppError> {
        let (Some(base_url), Some(api_key)) = (&self.base_url, &self.api_key) else {
            return Ok("当前未在环境变量或 Codex 配置中找到 OPENAI_BASE_URL / OPENAI_API_KEY。我可以先处理成绩查询和成绩录入；普通开放式对话需要配置模型凭证。".to_string());
        };
        env::set_var("OPENAI_BASE_URL", base_url);
        env::set_var("OPENAI_API_KEY", api_key);
        let mut messages = Vec::new();
        if let Some(history) = history {
            for item in history.iter().take(12) {
                if item.role == "user" || item.role == "assistant" {
                    messages.push(input_message(&item.role, &item.content));
                }
            }
        }
        let history_contains_current_message = history
            .and_then(|items| items.last())
            .is_some_and(|item| item.role == "user" && item.content == message);
        if !history_contains_current_message {
            messages.push(InputMessage::user_text(message));
        }
        if self.wire_api.as_deref() == Some("responses") {
            return self.chat_with_responses_api(base_url, api_key, message, history).await;
        }
        let provider_model = provider_model_name(&self.model);
        let client = ProviderClient::from_model(&provider_model)
            .map_err(|error| AppError::bad_request(format!("claw-code Provider 初始化失败：{error}")))?;
        let response = client
            .send_message(&MessageRequest {
                model: provider_model,
                max_tokens: 1200,
                messages,
                system: Some("你是 EduInsight 教育辅助 Agent。只能基于系统数据回答成绩、薄弱项和教学建议；不要虚构分数、排名、课堂表现或学生性格。".to_string()),
                tools: None,
                tool_choice: None,
                stream: false,
                temperature: Some(0.2),
                top_p: None,
                frequency_penalty: None,
                presence_penalty: None,
                stop: None,
                reasoning_effort: Some("low".to_string()),
            })
            .await
            .map_err(|error| AppError::bad_request(format!("claw-code 模型请求失败：{error}")))?;
        let text = response
            .content
            .into_iter()
            .filter_map(|block| match block {
                OutputContentBlock::Text { text } => Some(text),
                _ => None,
            })
            .collect::<Vec<_>>()
            .join("");
        Ok(if text.trim().is_empty() {
            "模型未返回有效文本。".to_string()
        } else {
            text
        })
    }

    async fn chat_with_responses_api(
        &self,
        base_url: &str,
        api_key: &str,
        message: &str,
        history: Option<&[AgentMessage]>,
    ) -> Result<String, AppError> {
        let mut input = vec![json!({
            "role": "system",
            "content": "你是 EduInsight 教育辅助 Agent。只能基于系统数据回答成绩、薄弱项和教学建议；不要虚构分数、排名、课堂表现或学生性格。"
        })];
        if let Some(history) = history {
            for item in history.iter().take(12) {
                if item.role == "user" || item.role == "assistant" {
                    input.push(json!({"role": item.role, "content": item.content}));
                }
            }
        }
        let history_contains_current_message = history
            .and_then(|items| items.last())
            .is_some_and(|item| item.role == "user" && item.content == message);
        if !history_contains_current_message {
            input.push(json!({"role": "user", "content": message}));
        }
        let body = self
            .client
            .post(responses_endpoint(base_url))
            .bearer_auth(api_key)
            .json(&json!({
                "model": self.model,
                "input": input,
                "max_output_tokens": 1200,
                "stream": true
            }))
            .send()
            .await
            .map_err(|error| AppError::bad_request(format!("Codex Responses 请求失败：{error}")))?;
        let status = body.status();
        let text = body
            .text()
            .await
            .map_err(|error| AppError::bad_request(format!("Codex Responses 响应读取失败：{error}")))?;
        if !status.is_success() {
            return Err(AppError::bad_request(format!(
                "Codex Responses 请求失败：HTTP {}，{}",
                status,
                text.chars().take(300).collect::<String>()
            )));
        }
        parse_responses_sse_text(&text).ok_or_else(|| {
            AppError::bad_request(format!(
                "Codex Responses 未返回有效文本：{}",
                text.chars().take(300).collect::<String>()
            ))
        })
    }
}

#[derive(Default)]
struct CodexModelConfig {
    base_url: Option<String>,
    api_key: Option<String>,
    wire_api: Option<String>,
}

impl CodexModelConfig {
    fn load() -> Self {
        let home = match env::var("HOME") {
            Ok(value) => PathBuf::from(value),
            Err(_) => return Self::default(),
        };
        let config_text = std::fs::read_to_string(home.join(".codex/config.toml")).unwrap_or_default();
        let auth_text = std::fs::read_to_string(home.join(".codex/auth.json")).unwrap_or_default();
        let provider = extract_toml_string(&config_text, "model_provider");
        let base_url = provider
            .as_deref()
            .and_then(|name| extract_provider_base_url(&config_text, name))
            .or_else(|| extract_toml_string(&config_text, "base_url"));
        let wire_api = provider
            .as_deref()
            .and_then(|name| extract_provider_string(&config_text, name, "wire_api"))
            .or_else(|| extract_toml_string(&config_text, "wire_api"));
        let api_key = serde_json::from_str::<Value>(&auth_text)
            .ok()
            .and_then(|value| value.get("OPENAI_API_KEY").and_then(Value::as_str).map(ToString::to_string));
        Self {
            base_url,
            api_key,
            wire_api,
        }
    }
}

fn input_message(role: &str, content: &str) -> InputMessage {
    InputMessage {
        role: role.to_string(),
        content: vec![InputContentBlock::Text {
            text: content.to_string(),
        }],
    }
}

fn provider_model_name(model: &str) -> String {
    if model.contains('/') {
        model.to_string()
    } else {
        format!("openai/{model}")
    }
}

fn extract_provider_base_url(config: &str, provider: &str) -> Option<String> {
    extract_provider_string(config, provider, "base_url")
}

fn extract_provider_string(config: &str, provider: &str, key: &str) -> Option<String> {
    let header = format!("[model_providers.{provider}]");
    let mut in_section = false;
    for line in config.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with('[') && trimmed.ends_with(']') {
            in_section = trimmed == header;
            continue;
        }
        if in_section && trimmed.starts_with(key) {
            return extract_value_after_equals(trimmed);
        }
    }
    None
}

fn extract_toml_string(config: &str, key: &str) -> Option<String> {
    for line in config.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with('[') {
            return None;
        }
        if trimmed.starts_with(key) {
            return extract_value_after_equals(trimmed);
        }
    }
    None
}

fn extract_value_after_equals(line: &str) -> Option<String> {
    line.split_once('=')
        .map(|(_, value)| value.trim().trim_matches('"').to_string())
        .filter(|value| !value.is_empty())
}

fn responses_endpoint(base_url: &str) -> String {
    let trimmed = base_url.trim_end_matches('/');
    if trimmed.ends_with("/responses") {
        trimmed.to_string()
    } else {
        format!("{trimmed}/responses")
    }
}

#[cfg(test)]
fn parse_responses_text(value: &Value) -> Option<String> {
    if let Some(text) = value.get("output_text").and_then(Value::as_str) {
        return Some(text.to_string());
    }
    let mut parts = Vec::new();
    if let Some(output) = value.get("output").and_then(Value::as_array) {
        for item in output {
            if let Some(content) = item.get("content").and_then(Value::as_array) {
                for block in content {
                    if let Some(text) = block.get("text").and_then(Value::as_str) {
                        parts.push(text.to_string());
                    }
                }
            }
        }
    }
    if !parts.is_empty() {
        return Some(parts.join(""));
    }
    value
        .pointer("/choices/0/message/content")
        .and_then(Value::as_str)
        .map(ToString::to_string)
}

fn parse_responses_sse_text(text: &str) -> Option<String> {
    let mut deltas = Vec::new();
    let mut final_text = None;
    for line in text.lines() {
        let Some(data) = line.strip_prefix("data: ") else {
            continue;
        };
        if data == "[DONE]" {
            continue;
        }
        let Ok(value) = serde_json::from_str::<Value>(data) else {
            continue;
        };
        match value.get("type").and_then(Value::as_str) {
            Some("response.output_text.delta") => {
                if let Some(delta) = value.get("delta").and_then(Value::as_str) {
                    deltas.push(delta.to_string());
                }
            }
            Some("response.output_text.done") => {
                final_text = value.get("text").and_then(Value::as_str).map(ToString::to_string);
            }
            _ => {}
        }
    }
    if !deltas.is_empty() {
        Some(deltas.join(""))
    } else {
        final_text
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_score_entry_pairs() {
        let pairs = parse_scores_from_text("给林一鸣录入初二数学期中考试：1题5分，2题7分，3题6分");
        assert_eq!(pairs, vec![("1".to_string(), 5.0), ("2".to_string(), 7.0), ("3".to_string(), 6.0)]);
    }

    #[test]
    fn finds_weak_metrics_below_total_rate() {
        let metrics = vec![
            Metric { name: "应用题".to_string(), score: 5.0, full_score: 10.0, score_rate: 0.5, question_count: 1, small_sample: true },
            Metric { name: "计算题".to_string(), score: 9.0, full_score: 10.0, score_rate: 0.9, question_count: 2, small_sample: false },
        ];
        let weak = find_weak(&metrics, 0.7);
        assert_eq!(weak.len(), 1);
        assert_eq!(weak[0].name, "应用题");
    }

    #[test]
    fn reads_codex_provider_base_url() {
        let config = r#"
model_provider = "lovbrowser"

[model_providers.lovbrowser]
base_url = "https://llmapi.lovbrowser.com/v1"
"#;
        assert_eq!(
            extract_provider_base_url(config, "lovbrowser"),
            Some("https://llmapi.lovbrowser.com/v1".to_string())
        );
    }

    #[test]
    fn reads_codex_provider_wire_api() {
        let config = r#"
model_provider = "lovbrowser"

[model_providers.lovbrowser]
wire_api = "responses"
"#;
        assert_eq!(
            extract_provider_string(config, "lovbrowser", "wire_api"),
            Some("responses".to_string())
        );
    }

    #[test]
    fn prefixes_openai_model_for_claw_provider_routing() {
        assert_eq!(provider_model_name("gpt-5.4-mini"), "openai/gpt-5.4-mini");
        assert_eq!(provider_model_name("openai/gpt-5.4-mini"), "openai/gpt-5.4-mini");
    }

    #[test]
    fn parses_responses_output_text() {
        let value = json!({"output": [{"content": [{"text": "你好"}]}]});
        assert_eq!(parse_responses_text(&value), Some("你好".to_string()));
    }

    #[test]
    fn parses_responses_sse_deltas() {
        let text = r#"event: response.output_text.delta
data: {"type":"response.output_text.delta","delta":"你好"}

event: response.output_text.delta
data: {"type":"response.output_text.delta","delta":"！"}
"#;
        assert_eq!(parse_responses_sse_text(text), Some("你好！".to_string()));
    }

    #[test]
    fn password_hash_does_not_store_plaintext_and_verifies() {
        let hash = hash_password("123456").expect("password should hash");
        assert_ne!(hash, "123456");
        assert!(verify_password("123456", &hash));
        assert!(!verify_password("wrong-password", &hash));
    }

    #[test]
    fn default_session_title_uses_first_twenty_chars() {
        assert_eq!(default_session_title("查询林一鸣初二数学期中考试成绩"), "查询林一鸣初二数学期中考试成绩");
        assert_eq!(default_session_title(""), "新会话");
        assert_eq!(default_session_title("abcdefghijklmnopqrstuvwxyz"), "abcdefghijklmnopqrst");
    }
}
