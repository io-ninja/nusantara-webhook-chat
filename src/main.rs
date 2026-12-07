mod agent;
mod config;
mod llm;
mod mcp;
mod routes;
mod session;
mod state;

use std::sync::Arc;
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenvy::dotenv().ok();
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .init();

    let config = config::Config::from_env();
    tracing::info!(
        source = %config.system_prompt_source,
        chars = config.system_prompt.chars().count(),
        "system prompt dimuat"
    );
    if !config.llm_configured() {
        tracing::warn!("LLM_API_KEY belum diisi — /api/chat akan menjawab 502 sampai key diisi");
    }
    if config.webhook_token.is_empty() {
        tracing::warn!("WEBHOOK_TOKEN kosong — webhook terbuka tanpa auth (mode dev)");
    }
    if config.api_key.is_empty() {
        tracing::warn!("API_KEY kosong — /api/* terbuka tanpa auth (mode dev)");
    }
    if config.mcp_intram_api_key.is_empty() {
        tracing::warn!("MCP_INTRAM_API_KEY kosong — server INTRAM akan di-skip");
    }

    let state = Arc::new(state::AppState::new(config.clone())?);

    // Discover MCP tools di background supaya server langsung bisa melayani
    // /health dan UI; /api/chat akan discover sendiri kalau cache masih kosong.
    let mcp = state.mcp.clone();
    tokio::spawn(async move {
        match mcp.discover().await {
            Ok(tools) => tracing::info!(n = tools.len(), "mcp discover selesai"),
            Err(e) => tracing::warn!(error = %e, "mcp discover awal gagal"),
        }
    });

    let app = routes::router(state);
    let addr = format!("{}:{}", config.host, config.port);
    let listener = tokio::net::TcpListener::bind(&addr).await?;
    tracing::info!(
        version = env!("CARGO_PKG_VERSION"),
        addr = %addr,
        "nusantara-webhook-chat jalan"
    );
    axum::serve(listener, app).await?;
    Ok(())
}
