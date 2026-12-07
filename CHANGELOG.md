# CHANGELOG — NUSANTARA Webhook Chat

Format mengikuti [Keep a Changelog](https://keepachangelog.com/id/1.1.0/).
Versi mengikuti [Semantic Versioning](https://semver.org/lang/id/).

## [0.2.1] — 2026-12-07

### Diperbaiki

- UI chat: jawaban streaming menampilkan `data: ` di tiap baris. Penyebab:
  server (axum SSE) memecah teks token multi-baris menjadi beberapa baris
  `data:`, sementara parser JS lama (regex `^event: (\w+)\ndata: ([\s\S]*)$`)
  hanya membuang prefix `data:` baris pertama — sisanya bocor mentah ke
  layar. Parser baru memproses SSE per baris: buang prefix `data: ` dari
  tiap baris, gabung dengan `\n`; komentar keep-alive (`:`) diabaikan.
  Webhook (`POST /webhook`) tidak terpengaruh: responsnya JSON biasa, bukan
  SSE, jadi tidak pernah mengandung prefix `data:`.

## [0.2.0] — 2026-12-07

### Ditambahkan

- System prompt bisa disesuaikan: file `system-prompt.md` di folder app
  dibaca saat start (env `SYSTEM_PROMPT_FILE`, default `system-prompt.md`);
  bila file tidak ada/kosong, dipakai prompt bawaan NUSANTARA.
- Prompt default baru: system prompt IntegrasiHub / DITJEN INTRAM dari Asca
  (13 bagian; bagian "DATA PENANYA" sintaks n8n diganti catatan integrasi,
  ditambah header pemetaan tool `nmcp__*` / `intram__*` vs nama tool di prompt).
- Override system prompt per-request: field opsional `system_prompt` di
  `POST /api/chat`, `POST /api/chat/stream`, dan `POST /webhook`.
- `system-prompt.md` di-mount read-only ke container (deploy.sh,
  docker-compose) supaya bisa diedit di VPS lalu recreate tanpa rebuild.
- Log startup mencatat sumber system prompt (`file:...` / `default bawaan`)
  dan jumlah karakternya.

### Diperbaiki

- `scripts/deploy.sh` kini me-mount `system-prompt.md` ke container.

## [0.1.0] — 2026-12-07

Rilis pertama.

### Ditambahkan

- Webhook AI agent (Rust, axum): `POST /webhook` dan `POST /webhook/:source`.
- Chat API: `POST /api/chat` (JSON) dan `POST /api/chat/stream` (SSE).
- Session chat: `POST/GET/DELETE /api/sessions` + `GET /api/sessions/:id`,
  tersimpan sebagai file JSON per sesi.
- Agent loop LLM <-> MCP (maks 8 iterasi tool, histori 20 pesan).
- LLM client OpenAI-compatible (base URL + key + model lewat env, bisa
  di-override per-request); default `clario/qwen3.8-flash` di `clariohub.id/v1`.
- MCP client hand-rolled (JSON-RPC 2.0 Streamable HTTP) untuk dua server:
  NUSANTARA MCP (18 tool, diverifikasi live) dan INTRAM RAG MCP (Bearer key,
  tool di-discover dinamis).
- Auth: `X-Api-Key` untuk `/api/*`, Bearer/`X-Webhook-Token` untuk webhook.
- UI chat contoh (satu file HTML, neo-brutalism): streaming, chip tool-call,
  daftar sesi, `sessionStorage`.
- `GET /health` (status + kesiapan LLM/MCP) dan `GET /api/config` (publik).
- Dockerfile multi-stage + docker-compose (port 8097, bind localhost).
- GitHub Actions autodeploy ke VPS `uy` + `scripts/deploy.sh` +
  `scripts/setup-deploy-key.sh`.
- Dokumentasi lengkap: AGENTS, PRD, REQUIREMENTS, API, ARCHITECTURE,
  BUSINESS_RULES, TASKS, CHANGELOG, VERSION, MCP.
