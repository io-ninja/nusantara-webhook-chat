# TASKS — NUSANTARA Webhook Chat

## v0.1.0 — selesai (2026-12-07)

- [x] Scaffold Rust: axum + tokio + reqwest + serde
- [x] Config env (LLM, 2 MCP, auth, guardrails)
- [x] MCP client hand-rolled: initialize / tools/list / tools/call, JSON + SSE
- [x] LLM client OpenAI-compatible: JSON + streaming SSE
- [x] Agent loop (maks 8 iterasi tool, histori 20 pesan, potong hasil 8000)
- [x] Session store file JSON (create/list/get/delete)
- [x] Endpoint: `/health`, `/api/config`, `/api/mcp/tools`, `/api/sessions`,
      `/api/chat`, `/api/chat/stream`, `/webhook`, `/webhook/:source`, `/`
- [x] Auth: `X-Api-Key` untuk `/api/*`, Bearer/`X-Webhook-Token` untuk webhook
- [x] UI chat contoh: streaming, chip tool, daftar sesi, sessionStorage
- [x] Dockerfile (multi-stage) + docker-compose (127.0.0.1:8097)
- [x] GitHub Actions autodeploy + `scripts/deploy.sh` + `scripts/setup-deploy-key.sh`
- [x] 10 dokumen: AGENTS, PRD, REQUIREMENTS, API, ARCHITECTURE,
      BUSINESS_RULES, TASKS, CHANGELOG, VERSION, MCP
- [x] Verifikasi live: nmcp `tools/list` 18 tool (2026-12-07)
- [ ] Push ke `io-ninja/nusantara-webhook-chat` (main) — BLOKIR 403
      "Resource not accessible by integration": App Muse belum dapat
      akses tulis; Asca bilang sudah "all repo" tapi 3x retry 2026-12-07
      tetap 403; repo masih berisi LICENSE saja
- [x] Deploy pertama ke VPS `uy` + tunnel `webhook.i-o.my.id` — LIVE
      2026-12-07 18:17 WIB via kirim file langsung (SFTP, bukan dari
      GitHub); `.env` di VPS masih placeholder, key asli diisi Asca
- [ ] GitHub Secrets `VPS_HOST` / `VPS_USER` / `VPS_SSH_KEY` diisi
      (jalankan `scripts/setup-deploy-key.sh` di VPS)
- [ ] Uji end-to-end produksi: webhook kereta + webhook INTRAM via
      `https://webhook.i-o.my.id`

## v0.2.0 — selesai (2026-12-07)

- [x] System prompt bisa disesuaikan (file `system-prompt.md` + env
      `SYSTEM_PROMPT_FILE` + override per-request `system_prompt`)
- [x] Prompt default = system prompt IntegrasiHub / DITJEN INTRAM dari
      Asca (Bagian DATA PENANYA n8n diganti catatan integrasi; header
      pemetaan tool `nmcp__*` / `intram__*` ditambahkan)
- [x] `system-prompt.md` di-mount read-only ke container (deploy.sh,
      docker-compose); log startup mencatat sumber prompt
- [ ] Uji end-to-end produksi dengan prompt INTRAM: tanya rute
      (mis. "cara ke Gambir dari Bekasi") via `https://webhook.i-o.my.id`

## v0.2.1 — selesai (2026-12-07)

- [x] Perbaikan UI: parser SSE buang prefix `data:` di tiap baris
      (penyebab: token multi-baris dipecah axum jadi banyak baris `data:`,
      regex lama cuma membuang prefix baris pertama)
- [x] Verifikasi parser dengan simulasi byte SSE ala axum (token
      multi-baris, event JSON, keep-alive); parser lama terbukti bocor

## v0.3.0 — selesai (2026-12-08)

- [x] Kopdes masuk cakupan topik system prompt (3 tool nmcp v1.5.0:
      `search_kopdes`, `kopdes_summary`, `kopdes_near`); sebelumnya
      pertanyaan Kopdes ditolak sebagai "di luar cakupan layanan"
- [x] `MCP.md`: daftar tool nmcp 18 → 21 + catatan data Kopdes

## v0.4.0 — selesai (2026-12-08)

- [x] Bus live masuk cakupan topik system prompt (4 tool nmcp v1.6.0:
      `list_bus_services`, `list_bus_koridor`/`bus_routes`,
      `get_live_buses`, `get_live_akap`); alur jawab bus live (Bagian 4.9)
      + pola respons (7.10) + contoh (Bagian 10)
- [x] Kopdes ditegaskan dalam cakupan: alur jawab sendiri (4.10) +
      pola respons (7.11) + contoh (Bagian 10)
- [x] `MCP.md`: daftar tool nmcp 21 → 26, server v1.5.0 → v1.6.0
- [x] `VERSION.md` diselaraskan (badan masih menyebut 0.2.1 saat header
      sudah 0.3.0); riwayat dilengkapi entry 0.3.0
- [ ] Uji end-to-end produksi: tanya bus live (mis. "bus AKAP yang
      sedang jalan" / "bus Trans Semarang koridor 1") via
      `https://webhook.i-o.my.id` — butuh backend `/api/bus/*` live dulu

## v0.2 — backlog (belum dijadwalkan)

- [ ] Reuse sesi MCP antar tool-call (simpan `Mcp-Session-Id` per server)
- [ ] Rate limiting per token/IP (mis. `tower-governor`)
- [ ] HMAC-SHA256 signature untuk webhook (`X-Webhook-Signature`)
- [ ] Pembersihan otomatis sesi kedaluwarsa (`SESSION_TTL_DAYS`)
- [ ] Migrasi session store ke SQLite (tetap satu file, tambah lock + query)
- [ ] Adapter Telegram: `POST /webhook/telegram` -> kirim jawaban via Bot API
- [ ] Adapter WhatsApp (via provider yang dipakai Asca)
- [ ] Batas biaya LLM: max token per sesi/hari + peringatan di log
- [ ] CORS origin spesifik (ganti `permissive` setelah UI produksi tetap)
- [ ] Test otomatis: unit (session store, MCP parse SSE) + integrasi
      (`/health`, `/webhook` dengan LLM mock)
- [ ] Dukungan multi-MCP dinamis dari env (tanpa ubah `McpHub::new`)
- [ ] Retry + timeout per-server MCP yang bisa diatur
- [ ] Metrics endpoint (`/metrics`, Prometheus) — latensi LLM/MCP, jumlah tool-call
