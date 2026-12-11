//! Agent loop: LLM <-> MCP tools.
//!
//! Satu pesan user -> (LLM -> tool-call -> MCP -> hasil tool -> LLM)* ->
//! balasan akhir. Loop berhenti saat LLM menjawab tanpa tool-call, atau
//! saat `MAX_TOOL_ITERATIONS` tercapai. Riwayat percakapan (N pesan terakhir)
//! selalu dikirim supaya agent ingat konteks sesi.

use anyhow::{anyhow, Result};
use serde::Serialize;
use serde_json::Value;
use std::sync::Arc;
use tokio::sync::mpsc;

use crate::llm::{ChatMessage, ToolCall};
use crate::session::{now_rfc3339, Session, StoredMessage};
use crate::state::AppState;

#[derive(Serialize, Clone, Debug)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum AgentEvent {
    Token(String),
    ToolStart {
        server: String,
        tool: String,
        /// Ringkasan argumen untuk UI progres (mis. "Cikampek", "Gambir → Bandung").
        #[serde(skip_serializing_if = "Option::is_none")]
        detail: Option<String>,
    },
    ToolDone {
        server: String,
        tool: String,
        ok: bool,
    },
    Status(String),
    Done {
        session_id: String,
        reply: String,
        tools_used: Vec<String>,
        usage: Option<Value>,
    },
    Error(String),
}

pub struct AgentReply {
    pub reply: String,
    pub tools_used: Vec<String>,
    pub usage: Option<Value>,
}

fn stored_to_chat(m: &StoredMessage) -> ChatMessage {
    ChatMessage {
        role: m.role.clone(),
        content: m.content.clone(),
        tool_calls: m.tool_calls.clone(),
        tool_call_id: m.tool_call_id.clone(),
        name: m.name.clone(),
    }
}

fn chat_to_stored(m: &ChatMessage) -> StoredMessage {
    StoredMessage {
        role: m.role.clone(),
        content: m.content.clone(),
        tool_calls: m.tool_calls.clone(),
        tool_call_id: m.tool_call_id.clone(),
        name: m.name.clone(),
        created_at: now_rfc3339(),
    }
}

pub async fn run_agent(
    state: Arc<AppState>,
    mut session: Session,
    user_text: &str,
    model: Option<String>,
    system_prompt: Option<String>,
    events: Option<mpsc::Sender<AgentEvent>>,
) -> Result<AgentReply> {
    if !state.config.llm_configured() {
        return Err(anyhow!("LLM_API_KEY belum diisi — isi dulu di file .env"));
    }
    let _permit = state
        .agent_semaphore
        .clone()
        .acquire_owned()
        .await
        .map_err(|_| anyhow!("server sibuk, coba lagi sebentar"))?;

    // Judul sesi otomatis dari pesan pertama.
    if session.messages.is_empty() && session.title == "Percakapan baru" {
        let t: String = user_text.chars().take(40).collect();
        session.title = t;
    }
    // Simpan pesan user dulu supaya tidak hilang kalau proses mati di tengah.
    let user_msg = ChatMessage::user(user_text);
    session.messages.push(chat_to_stored(&user_msg));
    session.updated_at = now_rfc3339();
    state.sessions.save(&session)?;

    // Siapkan histori + tools. System prompt: override per-request bila ada,
    // kalau tidak pakai yang dimuat dari file/default saat start.
    let system = system_prompt
        .as_deref()
        .unwrap_or(&state.config.system_prompt);
    let mut history: Vec<ChatMessage> = vec![ChatMessage::system(system)];
    let n = state.config.max_history_messages;
    let start = session.messages.len().saturating_sub(n + 1);
    for m in &session.messages[start..session.messages.len().saturating_sub(1)] {
        history.push(stored_to_chat(m));
    }
    history.push(user_msg.clone());

    let mut tools = state.mcp.cached_tools().await;
    if tools.is_empty() {
        if let Some(tx) = &events {
            let _ = tx
                .send(AgentEvent::Status("Menghubungkan ke MCP…".into()))
                .await;
        }
        tools = state.mcp.discover().await.unwrap_or_default();
    }

    let mut tools_used: Vec<String> = Vec::new();
    let mut final_reply = String::new();
    let mut usage: Option<Value> = None;

    for _ in 0..state.config.max_tool_iterations {
        // Streaming token: teruskan delta LLM ke channel events (kalau ada).
        let llm_reply = match &events {
            Some(tx) => {
                let (ttx, mut trx) = mpsc::channel::<String>(100);
                let tx2 = tx.clone();
                let fwd = tokio::spawn(async move {
                    while let Some(tok) = trx.recv().await {
                        if tx2.send(AgentEvent::Token(tok)).await.is_err() {
                            break;
                        }
                    }
                });
                let llm_reply = state
                    .llm
                    .chat(model.as_deref(), &history, &tools, Some(ttx))
                    .await?;
                // ttx sudah drop di dalam chat() -> forwarder selesai menguras.
                let _ = fwd.await;
                llm_reply
            }
            None => {
                state
                    .llm
                    .chat(model.as_deref(), &history, &tools, None)
                    .await?
            }
        };
        usage = llm_reply.usage.clone();
        let assistant = llm_reply.message.clone();
        history.push(assistant.clone());
        session.messages.push(chat_to_stored(&assistant));

        let calls: Vec<ToolCall> = assistant.tool_calls.clone().unwrap_or_default();
        if calls.is_empty() {
            final_reply = assistant.content.clone().unwrap_or_default();
            break;
        }
        for call in calls {
            let name = call.function.name.clone();
            let (server, tool) = match name.split_once("__") {
                Some((s, t)) => (s.to_string(), t.to_string()),
                None => ("?".to_string(), name.clone()),
            };
            let args: Value = serde_json::from_str(&call.function.arguments).unwrap_or(Value::Null);
            if let Some(tx) = &events {
                let _ = tx
                    .send(AgentEvent::ToolStart {
                        server: server.clone(),
                        tool: tool.clone(),
                        detail: tool_detail(&args),
                    })
                    .await;
            }
            let result = state.mcp.call(&name, args).await;
            let (ok, text) = match result {
                // Isi tool bisa berupa payload gagal terstruktur
                // ({"ok":false,...} / isError) walau JSON-RPC-nya sukses —
                // chip UI harus menandainya gagal, bukan hijau palsu.
                Ok(v) => (
                    v.get("ok").and_then(|x| x.as_bool()) != Some(false)
                        && v.get("isError").and_then(|x| x.as_bool()) != Some(true),
                    truncate(&serde_json::to_string(&v).unwrap_or_default(), 8000),
                ),
                Err(e) => (false, format!("Tool gagal: {e}")),
            };
            tools_used.push(name.clone());
            if let Some(tx) = &events {
                let _ = tx.send(AgentEvent::ToolDone { server, tool, ok }).await;
            }
            let tool_msg = ChatMessage::tool(call.id.clone(), text);
            history.push(tool_msg.clone());
            session.messages.push(chat_to_stored(&tool_msg));
        }
        state.sessions.save(&session)?;
    }

    if final_reply.is_empty() {
        final_reply =
            "Maaf, saya kehabisan langkah tool untuk menjawab itu. Coba tanyakan dengan cara lain."
                .to_string();
    }

    session.updated_at = now_rfc3339();
    state.sessions.save(&session)?;

    Ok(AgentReply {
        reply: final_reply,
        tools_used,
        usage,
    })
}

fn truncate(s: &str, max_chars: usize) -> String {
    if s.chars().count() <= max_chars {
        s.to_string()
    } else {
        let t: String = s.chars().take(max_chars).collect();
        format!("{t}\n…[dipotong, {max_chars} karakter pertama ditampilkan]")
    }
}

/// Argumen yang dibaca manusia dari panggilan tool (tempat, kata kunci, kode), untuk langkah
/// progres di UI. Hanya string pendek; koordinat/bbox/angka tidak ditampilkan.
fn tool_detail(args: &Value) -> Option<String> {
    let get = |k: &str| {
        args.get(k)
            .and_then(|v| v.as_str())
            .map(|s| s.chars().filter(|c| !c.is_control()).collect::<String>().trim().to_string())
            .filter(|s| !s.is_empty() && !s.chars().all(|c| c.is_ascii_digit() || ",.- ".contains(c)))
    };
    let text = match (get("from"), get("to")) {
        (Some(a), Some(b)) => Some(format!("{a} → {b}")),
        _ => ["place", "q", "query", "text", "name", "kategori", "jalur", "code", "plat", "layer"].iter().find_map(|k| get(k)),
    }?;
    Some(if text.chars().count() > 60 { text.chars().take(59).collect::<String>() + "…" } else { text })
}

#[cfg(test)]
mod detail_tests {
    use super::tool_detail;
    use serde_json::json;

    #[test]
    fn ringkas_argumen() {
        assert_eq!(tool_detail(&json!({"from": "Gambir", "to": "Bandung"})).as_deref(), Some("Gambir → Bandung"));
        assert_eq!(tool_detail(&json!({"q": "posko", "lat": -6.3})).as_deref(), Some("posko"));
        assert_eq!(tool_detail(&json!({"from": "-6.17,106.83", "to": "Bandung"})), None);
        assert_eq!(tool_detail(&json!({"bbox": "-7,106,-6,108"})), None);
        assert_eq!(tool_detail(&json!({"place": "a\u{7}b"})).as_deref(), Some("ab"));
        assert_eq!(tool_detail(&json!({"q": "x".repeat(80)})).unwrap().chars().count(), 60);
    }
}
