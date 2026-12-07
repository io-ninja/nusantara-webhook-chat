//! Client LLM OpenAI-compatible (`/chat/completions`), dengan dukungan
//! streaming SSE. Provider bisa diganti lewat env (base URL + key + model),
//! selama responsnya mengikuti format OpenAI.

use anyhow::{anyhow, Context, Result};
use futures_util::StreamExt;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use tokio::sync::mpsc;

use crate::config::Config;
use crate::mcp::McpTool;

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct ChatMessage {
    pub role: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tool_calls: Option<Vec<ToolCall>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tool_call_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

impl ChatMessage {
    pub fn user(content: impl Into<String>) -> Self {
        Self {
            role: "user".into(),
            content: Some(content.into()),
            tool_calls: None,
            tool_call_id: None,
            name: None,
        }
    }
    pub fn system(content: impl Into<String>) -> Self {
        Self {
            role: "system".into(),
            content: Some(content.into()),
            tool_calls: None,
            tool_call_id: None,
            name: None,
        }
    }
    pub fn tool(tool_call_id: impl Into<String>, content: impl Into<String>) -> Self {
        Self {
            role: "tool".into(),
            content: Some(content.into()),
            tool_calls: None,
            tool_call_id: Some(tool_call_id.into()),
            name: None,
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct ToolCall {
    pub id: String,
    #[serde(rename = "type")]
    pub kind: String,
    pub function: FunctionCall,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct FunctionCall {
    pub name: String,
    pub arguments: String,
}

pub struct LlmReply {
    pub message: ChatMessage,
    pub usage: Option<Value>,
}

#[derive(Clone)]
pub struct LlmClient {
    base_url: String,
    api_key: String,
    default_model: String,
    max_tokens: u32,
    http: reqwest::Client,
}

impl LlmClient {
    pub fn new(config: &Config) -> Self {
        Self {
            base_url: config.llm_base_url.trim_end_matches('/').to_string(),
            api_key: config.llm_api_key.clone(),
            default_model: config.llm_model.clone(),
            max_tokens: config.llm_max_tokens,
            http: reqwest::Client::builder()
                .timeout(std::time::Duration::from_secs(180))
                .build()
                .expect("reqwest client"),
        }
    }

    /// Satu giliran chat. Kalau `token_tx` diisi, delta konten di-stream
    /// lewat channel (untuk SSE ke browser) sambil tetap diakumulasi.
    pub async fn chat(
        &self,
        model: Option<&str>,
        messages: &[ChatMessage],
        tools: &[McpTool],
        token_tx: Option<mpsc::Sender<String>>,
    ) -> Result<LlmReply> {
        let model = model.unwrap_or(&self.default_model);
        let openai_tools: Vec<Value> = tools
            .iter()
            .map(|t| {
                let mut params = t.input_schema.clone();
                if params.get("type").is_none() {
                    params = json!({"type": "object", "properties": {}});
                }
                json!({
                    "type": "function",
                    "function": {
                        "name": t.qualified_name,
                        "description": t.description,
                        "parameters": params
                    }
                })
            })
            .collect();

        let mut body = json!({
            "model": model,
            "messages": messages,
            "max_tokens": self.max_tokens,
        });
        if !openai_tools.is_empty() {
            body["tools"] = json!(openai_tools);
            body["tool_choice"] = json!("auto");
        }

        if token_tx.is_some() {
            body["stream"] = json!(true);
            self.chat_stream(body, token_tx.unwrap()).await
        } else {
            body["stream"] = json!(false);
            let resp = self
                .http
                .post(format!("{}/chat/completions", self.base_url))
                .header("Authorization", format!("Bearer {}", self.api_key))
                .json(&body)
                .send()
                .await
                .context("POST LLM /chat/completions")?;
            let status = resp.status();
            let text = resp.text().await.unwrap_or_default();
            if !status.is_success() {
                return Err(anyhow!(
                    "LLM HTTP {status}: {}",
                    text.chars().take(500).collect::<String>()
                ));
            }
            let v: Value = serde_json::from_str(&text).context("LLM respons bukan JSON")?;
            let choice = v
                .get("choices")
                .and_then(|c| c.get(0))
                .ok_or_else(|| anyhow!("LLM respons tanpa choices"))?;
            let message: ChatMessage =
                serde_json::from_value(choice.get("message").cloned().unwrap_or(json!({})))
                    .context("LLM message tidak bisa di-parse")?;
            Ok(LlmReply {
                message,
                usage: v.get("usage").cloned(),
            })
        }
    }

    async fn chat_stream(&self, body: Value, token_tx: mpsc::Sender<String>) -> Result<LlmReply> {
        let resp = self
            .http
            .post(format!("{}/chat/completions", self.base_url))
            .header("Authorization", format!("Bearer {}", self.api_key))
            .json(&body)
            .send()
            .await
            .context("POST LLM /chat/completions (stream)")?;
        let status = resp.status();
        if !status.is_success() {
            let text = resp.text().await.unwrap_or_default();
            return Err(anyhow!(
                "LLM HTTP {status}: {}",
                text.chars().take(500).collect::<String>()
            ));
        }
        let mut content = String::new();
        let mut role = "assistant".to_string();
        // tool_calls diakumulasi per index: (id, name, arguments)
        let mut tcalls: Vec<(String, String, String)> = Vec::new();
        let mut usage: Option<Value> = None;
        let mut stream = resp.bytes_stream();
        let mut buf = String::new();
        while let Some(chunk) = stream.next().await {
            let chunk = chunk.context("membaca stream LLM")?;
            buf.push_str(&String::from_utf8_lossy(&chunk));
            while let Some(pos) = buf.find('\n') {
                let line: String = buf.drain(..=pos).collect();
                let line = line.trim();
                if let Some(data) = line.strip_prefix("data:") {
                    let data = data.trim();
                    if data == "[DONE]" {
                        continue;
                    }
                    let v: Value = match serde_json::from_str(data) {
                        Ok(v) => v,
                        Err(_) => continue,
                    };
                    if let Some(u) = v.get("usage") {
                        usage = Some(u.clone());
                    }
                    let Some(delta) = v
                        .get("choices")
                        .and_then(|c| c.get(0))
                        .and_then(|c| c.get("delta"))
                    else {
                        continue;
                    };
                    if let Some(r) = delta.get("role").and_then(|r| r.as_str()) {
                        role = r.to_string();
                    }
                    if let Some(c) = delta.get("content").and_then(|c| c.as_str()) {
                        content.push_str(c);
                        let _ = token_tx.send(c.to_string()).await;
                    }
                    if let Some(calls) = delta.get("tool_calls").and_then(|c| c.as_array()) {
                        for call in calls {
                            let idx =
                                call.get("index").and_then(|i| i.as_u64()).unwrap_or(0) as usize;
                            while tcalls.len() <= idx {
                                tcalls.push((String::new(), String::new(), String::new()));
                            }
                            let f = &call["function"];
                            if let Some(id) = call.get("id").and_then(|i| i.as_str()) {
                                tcalls[idx].0 = id.to_string();
                            }
                            if let Some(n) = f.get("name").and_then(|n| n.as_str()) {
                                tcalls[idx].1 = n.to_string();
                            }
                            if let Some(a) = f.get("arguments").and_then(|a| a.as_str()) {
                                tcalls[idx].2.push_str(a);
                            }
                        }
                    }
                }
            }
        }
        let tool_calls = if tcalls.is_empty() {
            None
        } else {
            Some(
                tcalls
                    .into_iter()
                    .enumerate()
                    .map(|(i, (id, name, args))| ToolCall {
                        id: if id.is_empty() {
                            format!("call_stream_{i}")
                        } else {
                            id
                        },
                        kind: "function".into(),
                        function: FunctionCall {
                            name,
                            arguments: args,
                        },
                    })
                    .collect(),
            )
        };
        Ok(LlmReply {
            message: ChatMessage {
                role,
                content: if content.is_empty() {
                    None
                } else {
                    Some(content)
                },
                tool_calls,
                tool_call_id: None,
                name: None,
            },
            usage,
        })
    }
}
