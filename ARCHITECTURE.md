# ARCHITECTURE — NUSANTARA Webhook Chat v0.1.0

## Gambaran besar

```
Telegram / WhatsApp / Website / cron
        │  POST /webhook (Bearer token)
        ▼
┌─────────────────────────────────────────────────┐
│  nusantara-webhook-chat (Rust, axum, 1 binary)  │
│                                                 │
│  routes.rs ──► agent.rs (loop LLM <-> MCP)      │
│     │              │                            │
│     ├─ /api/chat ─► llm.rs ──► LLM OpenAI-      │
│     ├─ /api/chat/stream (SSE)    compatible     │
│     ├─ /api/sessions ─► session.rs (file JSON)  │
│     └─ /api/mcp/tools ─► mcp.rs (JSON-RPC)      │
└──────┬───────────────────────────────┬──────────┘
       │ Streamable HTTP               │ Streamable HTTP
       ▼                               ▼
 nmcp.i-o.my.id                  mcp-rag-intram.nginovasi.id
 (NUSANTARA MCP, 18 tools)       (INTRAM RAG, Bearer key)
```

Tidak ada database, tidak ada queue. Semua state (sesi) di file JSON;
semua data live diambil on-demand dari MCP.

## Komponen

| File | Tanggung jawab |
|---|---|
| `src/main.rs` | Bootstrap: env, logging, state, discover MCP di background, serve |
| `src/config.rs` | Semua env var + default; validasi "sudah diisi atau belum" |
| `src/routes.rs` | Semua endpoint HTTP + auth (API key / webhook token) + SSE |
| `src/agent.rs` | Agent loop + system prompt + pemotongan hasil tool |
| `src/llm.rs` | Client LLM OpenAI-compatible (`/chat/completions`), JSON + SSE |
| `src/mcp.rs` | Client MCP hand-rolled (JSON-RPC 2.0 di atas Streamable HTTP) |
| `src/session.rs` | Session store file JSON (satu file per sesi) |
| `src/state.rs` | State bersama: config, LLM, MCP hub, sessions, semaphore |
| `web/index.html` | UI chat contoh (disajikan dari `/`, di-embed ke binary) |

## Alur request

### POST /webhook (dan /api/chat)

1. Auth: cek `WEBHOOK_TOKEN` / `X-Api-Key` (skip kalau env kosong = mode dev).
2. Validasi pesan (tidak kosong, ≤ 8000 karakter).
3. Muat sesi dari file (atau buat baru) — simpan pesan user langsung.
4. Ambil semaphore agent (maks `MAX_CONCURRENT_AGENTS`).
5. Agent loop (lihat bawah) sampai ada jawaban akhir.
6. Simpan sesi (pesan asisten + hasil tool) ke file JSON.
7. Kembalikan `{session_id, reply, tools_used, usage, model}`.

### POST /api/chat/stream

Sama, tapi agent loop berjalan di task terpisah dan mengirim event lewat
channel `mpsc` -> SSE ke browser: `token` (delta LLM), `tool_start` /
`tool_done`, lalu `done` berisi jawaban lengkap + `session_id`.

## Agent loop

```
history = [system_prompt] + 20 pesan terakhir sesi + pesan user
tools   = tool MCP yang ter-discover (nama nmcp__* / intram__*)
for i in 0..MAX_TOOL_ITERATIONS:
    reply = LLM.chat(history, tools)        # stream kalau ada pendengar SSE
    history += reply
    if reply.tool_calls kosong: return reply.content
    for call in reply.tool_calls:
        args = parse(call.arguments) atau {}
        result = MCP.call(call.name, args)  # route by prefix
        history += {role: "tool", content: potong(result, 8000)}
return "Maaf, saya kehabisan langkah tool…"
```

System prompt dimuat dari file `system-prompt.md` saat start (env
`SYSTEM_PROMPT_FILE`; bila file tidak ada/kosong dipakai prompt bawaan
NUSANTARA). Prompt default saat ini: system prompt IntegrasiHub /
DITJEN INTRAM (lihat `system-prompt.md`, termasuk header CATATAN INTEGRASI
tentang pemetaan nama tool). Per-request bisa di-override lewat field
`system_prompt` di `POST /api/chat`, `/api/chat/stream`, dan `/webhook`.

## MCP client (hand-rolled)

- Transport: `POST <url>` dengan header `Content-Type: application/json`,
  `Accept: application/json, text/event-stream`, dan `Authorization: Bearer`
  (hanya INTRAM). Header `Mcp-Session-Id` diteruskan kalau server
  mengembalikannya saat `initialize`.
- Method yang dipakai: `initialize` (protocol `2025-03-26`),
  `notifications/initialized`, `tools/list`, `tools/call`.
- Respons bisa JSON biasa atau SSE (`data:` lines) — keduanya di-parse,
  diambil pesan JSON-RPC terakhir yang punya `result`/`error`.
- `tools/call` mengembalikan `result.content[]`; bagian `text` digabung,
  lalu dicoba parse sebagai JSON — kalau gagal, dibungkus `{"text": …}`.
- Setiap `call` melakukan `initialize` ulang (stateless per panggilan).
  Tidak efisien, tapi benar dan sederhana; connection/session reuse ada di
  backlog v0.2.

## Session store

- `DATA_DIR/sessions/<uuid>.json` — pretty JSON, ditulis atomik
  (tulis `.tmp` lalu rename).
- Tidak ada migrasi, tidak ada lock antar-proses: satu instance service
  adalah pemilik folder ini (jangan jalankan dua instance dengan `DATA_DIR`
  yang sama).
- Pembersihan sesi kedaluwarsa (`SESSION_TTL_DAYS`) belum otomatis di v0.1
  — lihat TASKS.md.

## Deployment

```
GitHub (io-ninja/nusantara-webhook-chat, main)
        │ push
        ▼
GitHub Actions (.github/workflows/deploy.yml)
  appleboy/ssh-action, secrets: VPS_HOST / VPS_USER / VPS_SSH_KEY
        │ ssh
        ▼
VPS "uy" (43.159.43.206, ubuntu)
  ~/apps/nusantara-webhook-chat/
    ├─ .env            (dibuat manual sekali, TIDAK pernah di-overwrite)
    ├─ data/           (volume sesi, persisten antar-deploy)
    └─ scripts/deploy.sh: git pull -> nerdctl build
        -> nerdctl run -p 127.0.0.1:8097:8080 --env-file .env
        -> curl /health
        │
        ▼  http://127.0.0.1:8097
Cloudflare Tunnel "uy" (7ee3123f-…) ingress:
  webhook.i-o.my.id -> http://localhost:8097
  (DNS CNAME webhook -> <tunnel-id>.cfargotunnel.com, proxied)
```

- Container: `nerdctl`, image `nusantara-webhook-chat:latest`,
  `--restart unless-stopped`, user `nobody` di dalam image.
- Port 8097 dipilih karena 8094 (NUSANTARA backend), 8095, 8096
  (NUSANTARA MCP) sudah terpakai di VPS.
- `.env` di VPS dibuat sekali dari `.env.example` + key asli; deploy script
  menolak jalan kalau `.env` belum ada, dan tidak pernah menimpanya.

## Batas yang disadari (v0.1)

1. **Satu instance, satu folder data** — tanpa lock; jangan scale horizontal
   sebelum pindah ke SQLite/Postgres.
2. **MCP re-initialize per tool-call** — tambah ~1 RTT per tool; masih jauh
   di bawah latensi LLM.
3. **Blocking file I/O** — `std::fs` dipakai langsung di handler async;
   file sesi kecil (< 100 KB), dampaknya bisa diabaikan di volume v0.1.
4. **Tanpa rate limit & tanpa HMAC webhook** — hanya Bearer token.
5. **CORS permissive** — UI contoh bisa di-host di mana saja; ketatkan
   (`CorsLayer` dengan origin spesifik) kalau UI produksi sudah tetap.
