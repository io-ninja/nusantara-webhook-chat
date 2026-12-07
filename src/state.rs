//! State aplikasi yang di-share ke semua handler.

use std::sync::Arc;
use tokio::sync::Semaphore;

use crate::config::Config;
use crate::llm::LlmClient;
use crate::mcp::McpHub;
use crate::session::SessionStore;

pub struct AppState {
    pub config: Config,
    pub llm: LlmClient,
    pub mcp: Arc<McpHub>,
    pub sessions: SessionStore,
    /// Pembatas agent yang jalan bersamaan (jaga LLM & MCP tidak kebanjiran).
    pub agent_semaphore: Arc<Semaphore>,
}

impl AppState {
    pub fn new(config: Config) -> anyhow::Result<Self> {
        let llm = LlmClient::new(&config);
        let mcp = Arc::new(McpHub::new(&config));
        let sessions = SessionStore::new(&config.data_dir)?;
        let permits = config.max_concurrent_agents.max(1);
        Ok(Self {
            config,
            llm,
            mcp,
            sessions,
            agent_semaphore: Arc::new(Semaphore::new(permits)),
        })
    }
}

pub type SharedState = Arc<AppState>;
