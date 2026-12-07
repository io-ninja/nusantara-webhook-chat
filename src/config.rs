//! Konfigurasi dari environment variable. Tidak ada secret yang punya
//! nilai default — semua key wajib diisi lewat env / file `.env`.

use std::env;

#[derive(Debug, Clone)]
pub struct Config {
    pub host: String,
    pub port: u16,
    pub data_dir: String,
    /// Base URL LLM yang OpenAI-compatible, mis. https://clariohub.id/v1
    pub llm_base_url: String,
    /// API key LLM. WAJIB diisi; tidak ada default.
    pub llm_api_key: String,
    /// Model default, mis. clario/qwen3.8-flash
    pub llm_model: String,
    pub llm_max_tokens: u32,
    /// MCP NUSANTARA (Streamable HTTP). Publik, tanpa auth.
    pub mcp_nmcp_url: String,
    /// MCP knowledge base INTRAM (Streamable HTTP).
    pub mcp_intram_url: String,
    /// Bearer key untuk MCP INTRAM. WAJIB diisi untuk memakai server ini.
    pub mcp_intram_api_key: String,
    /// Bearer token untuk POST /webhook. Kosong = webhook terbuka (dev only).
    pub webhook_token: String,
    /// API key untuk /api/* (chat & sessions). Kosong = terbuka (dev only).
    pub api_key: String,
    /// Batas iterasi tool-call per satu balasan agent.
    pub max_tool_iterations: u8,
    /// Jumlah pesan histori yang dikirim ke LLM per balasan.
    pub max_history_messages: usize,
    /// Umur sesi (hari) sebelum dianggap kedaluwarsa (pembersihan manual, v0.2).
    #[allow(dead_code)]
    pub session_ttl_days: u64,
    /// Batas agent yang jalan bersamaan.
    pub max_concurrent_agents: usize,
    /// Isi system prompt agent (dimuat dari file saat start).
    pub system_prompt: String,
    /// Dari mana system prompt dimuat: "file:<path>" atau "default bawaan".
    pub system_prompt_source: String,
}

/// Prompt bawaan bila file `SYSTEM_PROMPT_FILE` tidak ada / kosong.
/// Prompt kustom ditaruh di `system-prompt.md` (lihat file itu).
const DEFAULT_SYSTEM_PROMPT: &str = "Kamu adalah asisten AI NUSANTARA — asisten yang membantu \
pengguna Indonesia dengan data transportasi dan komoditas Indonesia yang live, \
plus pengetahuan dari basis pengetahuan internal (INTRAM).\n\n\
ATURAN:\n\
- Jawab dalam Bahasa Indonesia, santai tapi jelas, kecuali pengguna memakai bahasa lain.\n\
- Untuk pertanyaan tentang kereta, kapal, pesawat, harga pangan/mineral, pelabuhan, \
  atau rencana perjalanan: PAKAI tool MCP yang tersedia, jangan mengarang angka.\n\
- Kalau tool mengembalikan data simulasi jadwal (bukan GPS live), sebutkan itu apa adanya.\n\
- Kalau data tidak ditemukan, bilang tidak ditemukan — jangan mengarang.\n\
- Ringkas hasil tool ke jawaban yang enak dibaca; sebut sumber datanya (mis. jadwal GAPEKA, \
  harga pasar WFP, data INTRAM).\n\
- Jangan pernah menampilkan API key, token, atau kredensial apa pun.";

fn env_or(key: &str, default: &str) -> String {
    env::var(key).unwrap_or_else(|_| default.to_string())
}

fn env_u16(key: &str, default: u16) -> u16 {
    env::var(key)
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(default)
}

fn env_u32(key: &str, default: u32) -> u32 {
    env::var(key)
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(default)
}

fn env_usize(key: &str, default: usize) -> usize {
    env::var(key)
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(default)
}

fn env_u8(key: &str, default: u8) -> u8 {
    env::var(key)
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(default)
}

fn env_u64(key: &str, default: u64) -> u64 {
    env::var(key)
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(default)
}

impl Config {
    pub fn from_env() -> Self {
        // System prompt: baca dari file bila ada, kalau tidak pakai default.
        let system_prompt_file = env_or("SYSTEM_PROMPT_FILE", "system-prompt.md");
        let (system_prompt, system_prompt_source) =
            match std::fs::read_to_string(&system_prompt_file) {
                Ok(text) if !text.trim().is_empty() => (text, format!("file:{system_prompt_file}")),
                _ => (
                    DEFAULT_SYSTEM_PROMPT.to_string(),
                    "default bawaan".to_string(),
                ),
            };
        Self {
            host: env_or("HOST", "0.0.0.0"),
            port: env_u16("PORT", 8080),
            data_dir: env_or("DATA_DIR", "./data"),
            llm_base_url: env_or("LLM_BASE_URL", "https://clariohub.id/v1"),
            llm_api_key: env_or("LLM_API_KEY", ""),
            llm_model: env_or("LLM_MODEL", "clario/qwen3.8-flash"),
            llm_max_tokens: env_u32("LLM_MAX_TOKENS", 2048),
            mcp_nmcp_url: env_or("MCP_NMCP_URL", "https://nmcp.i-o.my.id/mcp"),
            mcp_intram_url: env_or("MCP_INTRAM_URL", "https://mcp-rag-intram.nginovasi.id/mcp"),
            mcp_intram_api_key: env_or("MCP_INTRAM_API_KEY", ""),
            webhook_token: env_or("WEBHOOK_TOKEN", ""),
            api_key: env_or("API_KEY", ""),
            max_tool_iterations: env_u8("MAX_TOOL_ITERATIONS", 8),
            max_history_messages: env_usize("MAX_HISTORY_MESSAGES", 20),
            session_ttl_days: env_u64("SESSION_TTL_DAYS", 30),
            max_concurrent_agents: env_usize("MAX_CONCURRENT_AGENTS", 8),
            system_prompt,
            system_prompt_source,
        }
    }

    pub fn llm_configured(&self) -> bool {
        !self.llm_api_key.is_empty()
    }
}
