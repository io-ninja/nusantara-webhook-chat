# NUSANTARA Webhook Chat

Webhook AI agent (Rust) yang menghubungkan LLM OpenAI-compatible dengan dua
server MCP: **NUSANTARA MCP** (transportasi & komoditas Indonesia, live) dan
**INTRAM RAG MCP** (basis pengetahuan internal). Satu binary, satu container,
bisa dipasang di mana saja — dan bisa diintegrasikan ke Telegram, WhatsApp,
atau sistem lain lewat webhook.

- Live: **https://webhook.i-o.my.id** (VPS `uy`, via Cloudflare Tunnel)
- Repo: https://github.com/io-ninja/nusantara-webhook-chat

## Quickstart

```bash
cp .env.example .env   # isi LLM_API_KEY + MCP_INTRAM_API_KEY
cargo run              # dev: http://127.0.0.1:8080
# atau
docker compose up -d --build
```

Buka http://127.0.0.1:8097 untuk UI chat contoh.

## Endpoint

| Method | Path | Keterangan |
|---|---|---|
| GET | `/` | UI chat contoh |
| GET | `/health` | Status + kesiapan LLM/MCP |
| GET | `/api/config` | Konfigurasi publik (tanpa key) |
| GET | `/api/mcp/tools` | Daftar tool MCP yang ter-discover |
| POST | `/api/sessions` | Buat sesi chat |
| GET | `/api/sessions` | Daftar sesi |
| GET/DELETE | `/api/sessions/:id` | Baca / hapus sesi |
| POST | `/api/chat` | Chat (JSON, non-streaming) |
| POST | `/api/chat/stream` | Chat (SSE streaming) |
| POST | `/webhook` | Webhook generik (masuk dari sistem lain) |
| POST | `/webhook/:source` | Webhook dengan label sumber (mis. `telegram`) |

Detail lengkap: [API.md](API.md). Aturan main: [BUSINESS_RULES.md](BUSINESS_RULES.md).
Arsitektur: [ARCHITECTURE.md](ARCHITECTURE.md). MCP: [MCP.md](MCP.md).

## Dokumen

AGENTS.md · PRD.md · REQUIREMENTS.md · API.md · ARCHITECTURE.md ·
BUSINESS_RULES.md · TASKS.md · CHANGELOG.md · VERSION.md · MCP.md
