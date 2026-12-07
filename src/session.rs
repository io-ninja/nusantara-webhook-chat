//! Session store berbasis file JSON — satu file per sesi di `DATA_DIR/sessions/`.
//!
//! Sengaja tanpa database di v0.1: zero-dependency, gampang diinspeksi dan
//! di-backup (`tar` satu folder), cukup untuk webhook dengan volume wajar.
//! Jalur upgrade (SQLite/Postgres) dicatat di TASKS.md.
//! ID sesi divalidasi ketat (`[A-Za-z0-9_-]`) supaya tidak bisa path traversal.

use anyhow::{anyhow, Context, Result};
use chrono::Utc;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

use crate::llm::ToolCall;

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct StoredMessage {
    pub role: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub content: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tool_calls: Option<Vec<ToolCall>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tool_call_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    pub created_at: String,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Session {
    pub id: String,
    pub title: String,
    pub created_at: String,
    pub updated_at: String,
    pub messages: Vec<StoredMessage>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct SessionMeta {
    pub id: String,
    pub title: String,
    pub created_at: String,
    pub updated_at: String,
    pub message_count: usize,
}

impl Session {
    fn meta(&self) -> SessionMeta {
        SessionMeta {
            id: self.id.clone(),
            title: self.title.clone(),
            created_at: self.created_at.clone(),
            updated_at: self.updated_at.clone(),
            message_count: self.messages.len(),
        }
    }
}

#[derive(Clone)]
pub struct SessionStore {
    dir: PathBuf,
}

fn valid_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 64
        && id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
}

impl SessionStore {
    pub fn new(data_dir: &str) -> Result<Self> {
        let dir = PathBuf::from(data_dir).join("sessions");
        fs::create_dir_all(&dir).context("membuat folder sessions")?;
        Ok(Self { dir })
    }

    fn path(&self, id: &str) -> Result<PathBuf> {
        if !valid_id(id) {
            return Err(anyhow!("session id tidak valid"));
        }
        Ok(self.dir.join(format!("{id}.json")))
    }

    pub fn create(&self, title: Option<String>) -> Result<Session> {
        let now = Utc::now().to_rfc3339();
        let id = uuid::Uuid::new_v4().to_string();
        let session = Session {
            id: id.clone(),
            title: title.unwrap_or_else(|| "Percakapan baru".to_string()),
            created_at: now.clone(),
            updated_at: now,
            messages: Vec::new(),
        };
        self.save(&session)?;
        Ok(session)
    }

    pub fn get(&self, id: &str) -> Result<Option<Session>> {
        let path = self.path(id)?;
        if !path.exists() {
            return Ok(None);
        }
        let text = fs::read_to_string(&path).context("membaca file sesi")?;
        let session: Session = serde_json::from_str(&text).context("parse file sesi")?;
        Ok(Some(session))
    }

    pub fn list(&self) -> Result<Vec<SessionMeta>> {
        let mut metas = Vec::new();
        for entry in fs::read_dir(&self.dir).context("membaca folder sessions")? {
            let entry = entry?;
            let path = entry.path();
            if path.extension().and_then(|e| e.to_str()) != Some("json") {
                continue;
            }
            if let Ok(text) = fs::read_to_string(&path) {
                if let Ok(session) = serde_json::from_str::<Session>(&text) {
                    metas.push(session.meta());
                }
            }
        }
        metas.sort_by(|a, b| b.updated_at.cmp(&a.updated_at));
        Ok(metas)
    }

    pub fn save(&self, session: &Session) -> Result<()> {
        let path = self.path(&session.id)?;
        let tmp = path.with_extension("json.tmp");
        let text = serde_json::to_string_pretty(session)?;
        fs::write(&tmp, text).context("menulis file sesi")?;
        fs::rename(&tmp, &path).context("menyimpan file sesi")?;
        Ok(())
    }

    pub fn delete(&self, id: &str) -> Result<bool> {
        let path = self.path(id)?;
        if !path.exists() {
            return Ok(false);
        }
        fs::remove_file(&path).context("menghapus file sesi")?;
        Ok(true)
    }
}

pub fn now_rfc3339() -> String {
    Utc::now().to_rfc3339()
}
