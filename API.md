# API — NUSANTARA Webhook Chat v0.1.0

Base URL lokal: `http://127.0.0.1:8097` · Produksi: `https://webhook.i-o.my.id`

Semua respons JSON kecuali dinyatakan lain. Error selalu berbentuk
`{"error": "<pesan>"}` dengan status HTTP yang sesuai.

## Auth

| Endpoint | Auth |
|---|---|
| `GET /`, `GET /health`, `GET /api/config` | Tidak ada |
| `GET /api/mcp/tools`, `/api/sessions/*`, `/api/chat*` | Header `X-Api-Key: <API_KEY>` (kalau `API_KEY` di-set) |
| `POST /webhook*` | Header `Authorization: Bearer <WEBHOOK_TOKEN>` atau `X-Webhook-Token: <WEBHOOK_TOKEN>` (kalau `WEBHOOK_TOKEN` di-set) |

Kalau token env-nya kosong, endpoint terkait terbuka (mode dev). Di produksi
keduanya **wajib** diisi.

## GET /health

Status service + kesiapan komponen (tanpa panggilan jaringan).

```bash
curl https://webhook.i-o.my.id/health
```

```json
{
  "status": "ok",
  "version": "0.1.0",
  "llm_configured": true,
  "mcp": { "nmcp": true, "intram": true }
}
```

## GET /api/config

Konfigurasi publik (tidak mengandung key).

```json
{
  "version": "0.1.0",
  "llm_base_url": "https://clariohub.id/v1",
  "llm_model": "clario/qwen3.8-flash",
  "mcp_servers": [
    { "prefix": "nmcp", "name": "nusantara-mcp", "url": "https://nmcp.i-o.my.id/mcp" },
    { "prefix": "intram", "name": "mcp-rag-intram", "url": "https://mcp-rag-intram.nginovasi.id/mcp" }
  ],
  "max_tool_iterations": 8,
  "streaming": true
}
```

## GET /api/mcp/tools

Daftar tool MCP yang ter-discover (discover otomatis kalau cache kosong).

```json
{
  "count": 18,
  "tools": [
    {
      "qualified_name": "nmcp__get_live_trains",
      "server": "nmcp",
      "name": "get_live_trains",
      "description": "…",
      "input_schema": { "type": "object", "properties": { … } }
    }
  ]
}
```

## Sesi

### POST /api/sessions — buat sesi

```bash
curl -X POST https://webhook.i-o.my.id/api/sessions \
  -H "X-Api-Key: $API_KEY" -H 'Content-Type: application/json' \
  -d '{"title": "Tanya kereta"}'
```

```json
{ "id": "9b3f…", "title": "Tanya kereta", "created_at": "…", "updated_at": "…", "message_count": 0 }
```

### GET /api/sessions — daftar sesi

```json
{ "sessions": [ { "id": "…", "title": "…", "created_at": "…", "updated_at": "…", "message_count": 12 } ] }
```

### GET /api/sessions/:id — baca sesi + pesan

```json
{
  "id": "…", "title": "…", "created_at": "…", "updated_at": "…",
  "messages": [
    { "role": "user", "content": "…", "created_at": "…" },
    { "role": "assistant", "content": "…", "tool_calls": [ { "id": "…", "type": "function", "function": { "name": "nmcp__search_trains", "arguments": "{…}" } } ], "created_at": "…" },
    { "role": "tool", "content": "…", "tool_call_id": "…", "created_at": "…" }
  ]
}
```

### DELETE /api/sessions/:id — hapus sesi

`204 No Content` kalau berhasil, `404 {"error":"sesi tidak ditemukan"}` kalau tidak ada.

## POST /api/chat — chat JSON

```bash
curl -X POST https://webhook.i-o.my.id/api/chat \
  -H "X-Api-Key: $API_KEY" -H 'Content-Type: application/json' \
  -d '{"message": "Kereta apa yang lagi jalan di sekitar Semarang?"}'
```

Request: `{message: string (1–8000 karakter), session_id?: string, model?: string, system_prompt?: string}`.
Tanpa `session_id`, sesi baru dibuat otomatis. `system_prompt` meng-override
prompt dari file hanya untuk panggilan ini.

```json
{
  "session_id": "9b3f…",
  "reply": "Saat ini ada … kereta yang sedang jalan di sekitar Semarang …",
  "tools_used": ["nmcp__nearest_transit", "nmcp__get_live_trains"],
  "usage": { "prompt_tokens": 1234, "completion_tokens": 210, "total_tokens": 1444 },
  "model": "clario/qwen3.8-flash"
}
```

## POST /api/chat/stream — chat SSE

Request sama dengan `/api/chat`. Respons `text/event-stream`:

| Event | Data | Arti |
|---|---|---|
| `token` | teks (mentah) | Delta token jawaban, di-append |
| `tool_start` | `{"type":"tool_start","server":"nmcp","tool":"geocode_place","detail":"Cikampek"}` | Agent mulai memanggil tool. `detail` (opsional, maks 60 karakter) = ringkasan argumen yang dibaca manusia (tempat, kata kunci, "A → B"); koordinat/bbox tidak disertakan |
| `tool_done` | `{"type":"tool_done","server":"nmcp","tool":"get_live_trains","ok":true}` | Tool selesai (ok/false) |
| `status` | teks | Status, mis. "Menghubungkan ke MCP…" |
| `done` | `{"type":"done","session_id":"…","reply":"…","tools_used":[…],"usage":{…}}` | Selesai |
| `error` | teks | Gagal (mis. LLM belum dikonfigurasi) |

Contoh:

```
event: token
data: Saat

event: token
data:  ini ada

event: tool_start
data: {"type":"tool_start","server":"nmcp","tool":"get_live_trains"}

event: tool_done
data: {"type":"tool_done","server":"nmcp","tool":"get_live_trains","ok":true}

event: done
data: {"type":"done","session_id":"9b3f…","reply":"Saat ini ada …","tools_used":["nmcp__get_live_trains"],"usage":null}
```

## POST /webhook — webhook generik

Untuk sistem luar (bot Telegram/WhatsApp, website, cron, dsb).

```bash
curl -X POST https://webhook.i-o.my.id/webhook \
  -H "Authorization: Bearer $WEBHOOK_TOKEN" -H 'Content-Type: application/json' \
  -d '{"message": "Harga beras di pasar Semarang berapa?", "source": "telegram"}'
```

Request: `{message, session_id?, model?, source?, system_prompt?}`.
`system_prompt` meng-override prompt dari file hanya untuk panggilan ini.
Respons sama seperti `/api/chat`, ditambah `"source"`.

`POST /webhook/:source` — sama, `source` diambil dari path dan mengalahkan
`source` di body. Contoh: `POST /webhook/telegram`.

## Kode error

| Status | Arti |
|---|---|
| 400 | Request tidak valid (pesan kosong / terlalu panjang) |
| 401 | Token/API key salah atau tidak ada |
| 404 | Sesi tidak ditemukan |
| 502 | LLM/MCP gagal (mis. `LLM_API_KEY` belum diisi, LLM timeout) |
| 500 | Kesalahan server lain |
