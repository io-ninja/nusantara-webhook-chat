//! HTTP routes: webhook, chat (JSON + SSE), sessions, MCP introspection,
//! health, dan UI contoh.

use axum::{
    extract::{Path, State},
    http::{HeaderMap, StatusCode},
    response::{
        sse::{Event, KeepAlive, Sse},
        Html, IntoResponse, Response,
    },
    routing::{get, post},
    Json, Router,
};
use serde::Deserialize;
use serde_json::{json, Value};
use std::convert::Infallible;
use tokio::sync::mpsc;

use crate::agent::{run_agent, AgentEvent};
use crate::state::SharedState;

pub fn router(state: SharedState) -> Router {
    Router::new()
        .route("/", get(ui))
        .route("/health", get(health))
        .route("/api/config", get(get_config))
        .route("/api/mcp/tools", get(list_mcp_tools))
        .route("/api/sessions", post(create_session).get(list_sessions))
        .route(
            "/api/sessions/{id}",
            get(get_session).delete(delete_session),
        )
        .route("/api/chat", post(chat))
        .route("/api/chat/stream", post(chat_stream))
        .route("/webhook", post(webhook))
        .route("/webhook/{source}", post(webhook_source))
        .with_state(state)
}

// ---------- error ----------

struct ApiError(StatusCode, String);

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        (self.0, Json(json!({ "error": self.1 }))).into_response()
    }
}

impl From<anyhow::Error> for ApiError {
    fn from(e: anyhow::Error) -> Self {
        Self(StatusCode::INTERNAL_SERVER_ERROR, e.to_string())
    }
}

fn bad_request(msg: &str) -> ApiError {
    ApiError(StatusCode::BAD_REQUEST, msg.to_string())
}

fn not_found(msg: &str) -> ApiError {
    ApiError(StatusCode::NOT_FOUND, msg.to_string())
}

// ---------- auth ----------

fn check_api_key(state: &SharedState, headers: &HeaderMap) -> Result<(), ApiError> {
    let key = &state.config.api_key;
    if key.is_empty() {
        return Ok(());
    }
    let got = headers
        .get("x-api-key")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");
    if got == key {
        Ok(())
    } else {
        Err(ApiError(
            StatusCode::UNAUTHORIZED,
            "x-api-key tidak valid".into(),
        ))
    }
}

fn check_webhook_token(state: &SharedState, headers: &HeaderMap) -> Result<(), ApiError> {
    let token = &state.config.webhook_token;
    if token.is_empty() {
        return Ok(());
    }
    let bearer = headers
        .get("authorization")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("")
        .strip_prefix("Bearer ")
        .unwrap_or("")
        .to_string();
    let alt = headers
        .get("x-webhook-token")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("")
        .to_string();
    if bearer == *token || alt == *token {
        Ok(())
    } else {
        Err(ApiError(
            StatusCode::UNAUTHORIZED,
            "webhook token tidak valid".into(),
        ))
    }
}

// ---------- public ----------

async fn ui() -> Html<&'static str> {
    Html(include_str!("../web/index.html"))
}

async fn health(State(state): State<SharedState>) -> Json<Value> {
    let tools = state.mcp.cached_tools().await;
    Json(json!({
        "status": "ok",
        "version": env!("CARGO_PKG_VERSION"),
        "llm_configured": state.config.llm_configured(),
        "mcp": {
            "nmcp": tools.iter().any(|t| t.server == "nmcp"),
            "intram": tools.iter().any(|t| t.server == "intram"),
        },
    }))
}

async fn get_config(State(state): State<SharedState>) -> Json<Value> {
    let servers: Vec<Value> = state
        .mcp
        .servers()
        .iter()
        .map(|s| json!({ "prefix": s.prefix, "name": s.name, "url": s.url }))
        .collect();
    Json(json!({
        "version": env!("CARGO_PKG_VERSION"),
        "llm_base_url": state.config.llm_base_url,
        "llm_model": state.config.llm_model,
        "mcp_servers": servers,
        "max_tool_iterations": state.config.max_tool_iterations,
        "streaming": true,
    }))
}

async fn list_mcp_tools(State(state): State<SharedState>) -> Result<Json<Value>, ApiError> {
    let mut tools = state.mcp.cached_tools().await;
    if tools.is_empty() {
        tools = state.mcp.discover().await.unwrap_or_default();
    }
    let list: Vec<Value> = tools
        .iter()
        .map(|t| {
            json!({
                "qualified_name": t.qualified_name,
                "server": t.server,
                "name": t.name,
                "description": t.description,
                "input_schema": t.input_schema,
            })
        })
        .collect();
    Ok(Json(json!({ "count": list.len(), "tools": list })))
}

// ---------- sessions ----------

#[derive(Deserialize)]
struct CreateSessionBody {
    title: Option<String>,
}

async fn create_session(
    State(state): State<SharedState>,
    headers: HeaderMap,
    Json(body): Json<CreateSessionBody>,
) -> Result<(StatusCode, Json<Value>), ApiError> {
    check_api_key(&state, &headers)?;
    let session = state.sessions.create(body.title)?;
    Ok((
        StatusCode::CREATED,
        Json(json!({
            "id": session.id,
            "title": session.title,
            "created_at": session.created_at,
            "updated_at": session.updated_at,
            "message_count": 0,
        })),
    ))
}

async fn list_sessions(
    State(state): State<SharedState>,
    headers: HeaderMap,
) -> Result<Json<Value>, ApiError> {
    check_api_key(&state, &headers)?;
    let list = state.sessions.list()?;
    Ok(Json(json!({ "sessions": list })))
}

async fn get_session(
    State(state): State<SharedState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Result<Json<Value>, ApiError> {
    check_api_key(&state, &headers)?;
    match state.sessions.get(&id)? {
        Some(s) => Ok(Json(json!(s))),
        None => Err(not_found("sesi tidak ditemukan")),
    }
}

async fn delete_session(
    State(state): State<SharedState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Result<StatusCode, ApiError> {
    check_api_key(&state, &headers)?;
    if state.sessions.delete(&id)? {
        Ok(StatusCode::NO_CONTENT)
    } else {
        Err(not_found("sesi tidak ditemukan"))
    }
}

// ---------- chat ----------

#[derive(Deserialize)]
struct ChatRequest {
    session_id: Option<String>,
    message: String,
    model: Option<String>,
    /// Override system prompt untuk panggilan ini (opsional).
    system_prompt: Option<String>,
}

fn validate_message(raw: &str) -> Result<String, ApiError> {
    let m = raw.trim().to_string();
    if m.is_empty() {
        return Err(bad_request("message tidak boleh kosong"));
    }
    if m.chars().count() > 8000 {
        return Err(bad_request("message maksimal 8000 karakter"));
    }
    Ok(m)
}

async fn chat(
    State(state): State<SharedState>,
    headers: HeaderMap,
    Json(body): Json<ChatRequest>,
) -> Result<Json<Value>, ApiError> {
    check_api_key(&state, &headers)?;
    let message = validate_message(&body.message)?;
    let session = match &body.session_id {
        Some(id) => state
            .sessions
            .get(id)?
            .ok_or_else(|| not_found("sesi tidak ditemukan"))?,
        None => state.sessions.create(None)?,
    };
    let session_id = session.id.clone();
    let reply = run_agent(
        state.clone(),
        session,
        &message,
        body.model.clone(),
        body.system_prompt,
        None,
    )
    .await
    .map_err(|e| ApiError(StatusCode::BAD_GATEWAY, e.to_string()))?;
    Ok(Json(json!({
        "session_id": session_id,
        "reply": reply.reply,
        "tools_used": reply.tools_used,
        "usage": reply.usage,
        "model": body.model.unwrap_or_else(|| state.config.llm_model.clone()),
    })))
}

async fn chat_stream(
    State(state): State<SharedState>,
    headers: HeaderMap,
    Json(body): Json<ChatRequest>,
) -> Result<Sse<impl futures_util::Stream<Item = Result<Event, Infallible>>>, ApiError> {
    check_api_key(&state, &headers)?;
    let message = validate_message(&body.message)?;
    let session = match &body.session_id {
        Some(id) => state
            .sessions
            .get(id)?
            .ok_or_else(|| not_found("sesi tidak ditemukan"))?,
        None => state.sessions.create(None)?,
    };
    let model = body.model.clone();
    let system_prompt = body.system_prompt.clone();
    let session_id = session.id.clone();
    let (etx, erx) = mpsc::channel::<AgentEvent>(100);
    let state2 = state.clone();
    tokio::spawn(async move {
        match run_agent(
            state2,
            session,
            &message,
            model,
            system_prompt,
            Some(etx.clone()),
        )
        .await
        {
            Ok(reply) => {
                let _ = etx
                    .send(AgentEvent::Done {
                        session_id,
                        reply: reply.reply,
                        tools_used: reply.tools_used,
                        usage: reply.usage,
                    })
                    .await;
            }
            Err(e) => {
                let _ = etx.send(AgentEvent::Error(e.to_string())).await;
            }
        }
    });
    let stream = async_stream::stream! {
        let mut rx = erx;
        while let Some(ev) = rx.recv().await {
            let (name, data) = match &ev {
                AgentEvent::Token(t) => ("token", t.clone()),
                AgentEvent::ToolStart { .. } => ("tool_start", serde_json::to_string(&ev).unwrap_or_default()),
                AgentEvent::ToolDone { .. } => ("tool_done", serde_json::to_string(&ev).unwrap_or_default()),
                AgentEvent::Status(s) => ("status", s.clone()),
                AgentEvent::Done { .. } => ("done", serde_json::to_string(&ev).unwrap_or_default()),
                AgentEvent::Error(e) => ("error", e.clone()),
            };
            yield Ok::<Event, Infallible>(Event::default().event(name).data(data));
        }
    };
    Ok(Sse::new(stream).keep_alive(KeepAlive::new().interval(std::time::Duration::from_secs(15))))
}

// ---------- webhook ----------

#[derive(Deserialize)]
struct WebhookRequest {
    message: String,
    session_id: Option<String>,
    model: Option<String>,
    source: Option<String>,
    /// Override system prompt untuk panggilan ini (opsional).
    system_prompt: Option<String>,
}

async fn webhook(
    State(state): State<SharedState>,
    headers: HeaderMap,
    Json(body): Json<WebhookRequest>,
) -> Result<Json<Value>, ApiError> {
    webhook_inner(state, headers, body, None).await
}

async fn webhook_source(
    State(state): State<SharedState>,
    headers: HeaderMap,
    Path(source): Path<String>,
    Json(body): Json<WebhookRequest>,
) -> Result<Json<Value>, ApiError> {
    webhook_inner(state, headers, body, Some(source)).await
}

async fn webhook_inner(
    state: SharedState,
    headers: HeaderMap,
    body: WebhookRequest,
    path_source: Option<String>,
) -> Result<Json<Value>, ApiError> {
    check_webhook_token(&state, &headers)?;
    let message = validate_message(&body.message)?;
    let source = path_source.or(body.source);
    let session = match &body.session_id {
        Some(id) => state
            .sessions
            .get(id)?
            .ok_or_else(|| not_found("sesi tidak ditemukan"))?,
        None => state.sessions.create(source.clone())?,
    };
    let session_id = session.id.clone();
    let reply = run_agent(
        state.clone(),
        session,
        &message,
        body.model.clone(),
        body.system_prompt,
        None,
    )
    .await
    .map_err(|e| ApiError(StatusCode::BAD_GATEWAY, e.to_string()))?;
    Ok(Json(json!({
        "session_id": session_id,
        "reply": reply.reply,
        "tools_used": reply.tools_used,
        "usage": reply.usage,
        "model": body.model.unwrap_or_else(|| state.config.llm_model.clone()),
        "source": source,
    })))
}
