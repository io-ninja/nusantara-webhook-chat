//! MCP client hand-rolled (tanpa SDK): JSON-RPC 2.0 di atas Streamable HTTP.
//!
//! Kenapa hand-rolled: kedua server MCP yang dipakai sudah Streamable HTTP
//! standar; client ini cuma butuh `initialize`, `tools/list`, `tools/call`.
//! Satu file, tanpa ketergantungan SDK yang API-nya cepat berubah, dan
//! header auth per-server (Bearer untuk INTRAM) jadi eksplisit.
//!
//! Penamaan tool ke LLM: `<server>__<tool>`, mis. `nmcp__get_live_trains`
//! dan `intram__search`. Prefix dipotong lagi saat memanggil server aslinya.

use anyhow::{anyhow, Context, Result};
use serde_json::{json, Value};
use tokio::sync::RwLock;

use crate::config::Config;

#[derive(Clone, Debug)]
pub struct McpServer {
    pub prefix: &'static str,
    pub name: &'static str,
    pub url: String,
    pub auth: Option<String>,
}

#[derive(Clone, Debug)]
pub struct McpTool {
    /// Nama yang dilihat LLM, mis. `nmcp__get_live_trains`.
    pub qualified_name: String,
    /// Prefix server: `nmcp` / `intram`.
    pub server: String,
    /// Nama asli di server MCP.
    pub name: String,
    pub description: String,
    pub input_schema: Value,
}

pub struct McpHub {
    servers: Vec<McpServer>,
    http: reqwest::Client,
    tools_cache: RwLock<Vec<McpTool>>,
}

impl McpHub {
    pub fn new(config: &Config) -> Self {
        let servers = vec![
            McpServer {
                prefix: "nmcp",
                name: "nusantara-mcp",
                url: config.mcp_nmcp_url.clone(),
                auth: None,
            },
            McpServer {
                prefix: "intram",
                name: "mcp-rag-intram",
                url: config.mcp_intram_url.clone(),
                auth: if config.mcp_intram_api_key.is_empty() {
                    None
                } else {
                    Some(config.mcp_intram_api_key.clone())
                },
            },
        ];
        Self {
            servers,
            http: reqwest::Client::builder()
                .timeout(std::time::Duration::from_secs(60))
                .build()
                .expect("reqwest client"),
            tools_cache: RwLock::new(Vec::new()),
        }
    }

    pub fn servers(&self) -> &[McpServer] {
        &self.servers
    }

    /// Tool yang sudah di-discover (cache). Kosong kalau belum pernah discover.
    pub async fn cached_tools(&self) -> Vec<McpTool> {
        self.tools_cache.read().await.clone()
    }

    /// Discover tools dari semua server: initialize -> notifications/initialized
    /// -> tools/list. Hasil di-cache; panggil ulang untuk refresh.
    pub async fn discover(&self) -> Result<Vec<McpTool>> {
        let mut all = Vec::new();
        for server in &self.servers {
            match self.discover_server(server).await {
                Ok(mut tools) => {
                    tracing::info!(
                        server = server.prefix,
                        n = tools.len(),
                        "mcp tools discovered"
                    );
                    all.append(&mut tools);
                }
                Err(e) => {
                    tracing::warn!(server = server.prefix, error = ?e, "mcp discover failed, server skipped");
                }
            }
        }
        let mut cache = self.tools_cache.write().await;
        *cache = all.clone();
        Ok(all)
    }

    async fn discover_server(&self, server: &McpServer) -> Result<Vec<McpTool>> {
        let mut session: Option<String> = None;
        // 1. initialize
        let init = self
            .rpc(
                server,
                "initialize",
                json!({
                    "protocolVersion": "2025-03-26",
                    "capabilities": {},
                    "clientInfo": {"name": "nusantara-webhook-chat", "version": env!("CARGO_PKG_VERSION")}
                }),
                &mut session,
            )
            .await
            .with_context(|| format!("initialize {}", server.prefix))?;
        tracing::debug!(server = server.prefix, result = %init, "mcp initialize ok");
        // 2. notifications/initialized (tanpa id; abaikan error)
        let _ = self
            .rpc(server, "notifications/initialized", json!({}), &mut session)
            .await;
        // 3. tools/list
        let listed = self
            .rpc(server, "tools/list", json!({}), &mut session)
            .await
            .with_context(|| format!("tools/list {}", server.prefix))?;
        let tools = listed
            .get("tools")
            .and_then(|t| t.as_array())
            .cloned()
            .unwrap_or_default();
        Ok(tools
            .into_iter()
            .map(|t| {
                let name = t
                    .get("name")
                    .and_then(|v| v.as_str())
                    .unwrap_or("unknown")
                    .to_string();
                McpTool {
                    qualified_name: format!("{}__{}", server.prefix, name),
                    server: server.prefix.to_string(),
                    name: name.clone(),
                    description: t
                        .get("description")
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .to_string(),
                    input_schema: t.get("inputSchema").cloned().unwrap_or(json!({
                        "type": "object",
                        "properties": {}
                    })),
                }
            })
            .collect())
    }

    /// Panggil satu tool berdasarkan nama qualified (`nmcp__get_live_trains`).
    pub async fn call(&self, qualified_name: &str, args: Value) -> Result<Value> {
        let (prefix, name) = qualified_name
            .split_once("__")
            .ok_or_else(|| anyhow!("nama tool tidak qualified: {qualified_name}"))?;
        let server = self
            .servers
            .iter()
            .find(|s| s.prefix == prefix)
            .ok_or_else(|| anyhow!("server mcp tidak dikenal: {prefix}"))?;
        let started = std::time::Instant::now();
        let mut session: Option<String> = None;
        let _ = self
            .rpc(
                server,
                "initialize",
                json!({
                    "protocolVersion": "2025-03-26",
                    "capabilities": {},
                    "clientInfo": {"name": "nusantara-webhook-chat", "version": env!("CARGO_PKG_VERSION")}
                }),
                &mut session,
            )
            .await;
        // Handshake MCP yang lengkap: initialize -> notifications/initialized
        // -> tools/call (sebelumnya notifikasi ini dilewati di jalur call).
        let _ = self
            .rpc(server, "notifications/initialized", json!({}), &mut session)
            .await;
        let result = match self
            .rpc(
                server,
                "tools/call",
                json!({"name": name, "arguments": args}),
                &mut session,
            )
            .await
        {
            Ok(r) => r,
            Err(e) => {
                tracing::warn!(
                    server = prefix,
                    tool = name,
                    duration_ms = started.elapsed().as_millis() as u64,
                    error = %e,
                    "mcp tool call failed"
                );
                return Err(e).with_context(|| format!("tools/call {qualified_name}"));
            }
        };
        // result.content: [{type:"text", text:"..."}] — gabung jadi satu Value.
        let mut texts = Vec::new();
        if let Some(content) = result.get("content").and_then(|c| c.as_array()) {
            for item in content {
                if let Some(text) = item.get("text").and_then(|t| t.as_str()) {
                    texts.push(text.to_string());
                }
            }
        }
        let joined = texts.join("\n");
        let value = if joined.trim().is_empty() {
            result
        } else {
            match serde_json::from_str::<Value>(&joined) {
                Ok(v) => v,
                Err(_) => json!({ "text": joined }),
            }
        };
        // Log ringkas tiap tool-call (tanpa argumen/isi/key) supaya kegagalan
        // di sisi server MCP — mis. kb_search INTRAM yang membalas
        // {"ok":false,"error":"403 Forbidden"} sebagai isi tool, bukan error
        // JSON-RPC — terlihat di log, tidak tertelan diam-diam.
        let tool_error = value
            .get("error")
            .and_then(|e| e.as_str())
            .map(|e| e.chars().take(120).collect::<String>());
        let ok = value.get("ok").and_then(|v| v.as_bool()) != Some(false)
            && value.get("isError").and_then(|v| v.as_bool()) != Some(true);
        if ok {
            tracing::info!(
                server = prefix,
                tool = name,
                duration_ms = started.elapsed().as_millis() as u64,
                "mcp tool call ok"
            );
        } else {
            tracing::warn!(
                server = prefix,
                tool = name,
                duration_ms = started.elapsed().as_millis() as u64,
                error = tool_error.as_deref().unwrap_or("ok:false"),
                "mcp tool call returned failure payload"
            );
        }
        Ok(value)
    }

    /// Satu request JSON-RPC. Menangani dua bentuk respons Streamable HTTP:
    /// JSON biasa, atau `text/event-stream` (ambil pesan `data:` terakhir).
    async fn rpc(
        &self,
        server: &McpServer,
        method: &str,
        params: Value,
        session: &mut Option<String>,
    ) -> Result<Value> {
        let mut req = self
            .http
            .post(&server.url)
            .header("Content-Type", "application/json")
            .header("Accept", "application/json, text/event-stream");
        if let Some(token) = &server.auth {
            req = req.header("Authorization", format!("Bearer {token}"));
        }
        if let Some(sid) = session.as_ref() {
            req = req.header("Mcp-Session-Id", sid);
        }
        let is_notification = method.starts_with("notifications/");
        let body = if is_notification {
            json!({"jsonrpc": "2.0", "method": method, "params": params})
        } else {
            json!({"jsonrpc": "2.0", "id": 1, "method": method, "params": params})
        };
        let resp = req
            .json(&body)
            .send()
            .await
            .with_context(|| format!("POST {} ({method})", server.url))?;
        if let Some(sid) = resp.headers().get("mcp-session-id") {
            if let Ok(s) = sid.to_str() {
                *session = Some(s.to_string());
            }
        }
        let status = resp.status();
        let text = resp.text().await.unwrap_or_default();
        if !status.is_success() {
            return Err(anyhow!(
                "mcp {} {} -> HTTP {}: {}",
                server.prefix,
                method,
                status,
                text.chars().take(300).collect::<String>()
            ));
        }
        if is_notification {
            return Ok(json!({}));
        }
        // Respons SSE: ambil baris `data:` terakhir yang valid JSON-RPC.
        let mut message: Option<Value> = None;
        for line in text.lines() {
            if let Some(data) = line.strip_prefix("data:") {
                if let Ok(v) = serde_json::from_str::<Value>(data.trim()) {
                    message = Some(v);
                }
            }
        }
        let msg = match message {
            Some(m) => m,
            None => serde_json::from_str::<Value>(&text).with_context(|| {
                format!(
                    "mcp {} respons bukan JSON: {}",
                    server.prefix,
                    text.chars().take(200).collect::<String>()
                )
            })?,
        };
        if let Some(err) = msg.get("error") {
            return Err(anyhow!("mcp {} {method} error: {err}", server.prefix));
        }
        msg.get("result")
            .cloned()
            .ok_or_else(|| anyhow!("mcp {} {method}: respons tanpa result", server.prefix))
    }
}
