# REQUIREMENTS — NUSANTARA Webhook Chat v0.1.0

## Fungsional

### Webhook & chat

- **REQ-F-01** `POST /webhook` menerima `{message, session_id?, model?, source?}`
  dan mengembalikan `{session_id, reply, tools_used, usage, model, source}`.
- **REQ-F-02** `POST /webhook/:source` sama dengan REQ-F-01, `source` diambil
  dari path (mis. `telegram`, `whatsapp`, `web`).
- **REQ-F-03** `POST /api/chat` menerima `{session_id?, message, model?}` dan
  mengembalikan jawaban lengkap (non-streaming).
- **REQ-F-04** `POST /api/chat/stream` mengembalikan SSE dengan event
  `token`, `tool_start`, `tool_done`, `status`, `done`, `error`.
- **REQ-F-05** Pesan kosong ditolak (400). Pesan > 8000 karakter ditolak (400).
- **REQ-F-06** `model` per-request boleh meng-override `LLM_MODEL` env.

### Agent loop

- **REQ-F-07** Agent mengirim riwayat N pesan terakhir sesi ke LLM
  (`MAX_HISTORY_MESSAGES`, default 20) + system prompt Bahasa Indonesia.
- **REQ-F-08** Agent memanggil tool MCP sampai LLM menjawab tanpa tool-call,
  atau sampai `MAX_TOOL_ITERATIONS` (default 8) tercapai.
- **REQ-F-09** Hasil tool yang > 8000 karakter dipotong sebelum dikirim ke LLM.
- **REQ-F-10** Tool MCP diekspos ke LLM dengan nama `<server>__<tool>`
  (`nmcp__*`, `intram__*`); prefix di-route ke server yang benar.
- **REQ-F-11** Kalau `LLM_API_KEY` kosong, `/api/chat` dan `/webhook`
  menjawab 502 dengan pesan yang jelas; service tetap boot dan `/health`
  tetap 200.

### Sesi

- **REQ-F-12** Sesi dibuat otomatis kalau `session_id` tidak dikirim.
- **REQ-F-13** `GET /api/sessions` mengembalikan daftar sesi (tanpa isi pesan),
  urut `updated_at` menurun.
- **REQ-F-14** `GET /api/sessions/:id` mengembalikan sesi + seluruh pesan.
- **REQ-F-15** `DELETE /api/sessions/:id` menghapus sesi (204; 404 kalau tidak ada).
- **REQ-F-16** Sesi tersimpan sebagai satu file JSON per sesi di
  `DATA_DIR/sessions/`; restart container tidak menghilangkan sesi.
- **REQ-F-17** ID sesi hanya boleh `[A-Za-z0-9_-]` (cegah path traversal).
- **REQ-F-18** Judul sesi otomatis dari 40 karakter pertama pesan pertama.

### MCP

- **REQ-F-19** Saat start, service men-discover tool dari kedua server MCP
  (`initialize` -> `tools/list`) di background; kalau satu server gagal,
  server lain tetap dipakai.
- **REQ-F-20** `GET /api/mcp/tools` mengembalikan tool yang ter-discover;
  kalau cache kosong, discover dulu.
- **REQ-F-21** MCP client harus menangani respons JSON biasa maupun
  `text/event-stream` (Streamable HTTP).
- **REQ-F-22** INTRAM dipanggil dengan header `Authorization: Bearer
  <MCP_INTRAM_API_KEY>`; NMCP tanpa auth.

### UI contoh

- **REQ-F-23** `GET /` menyajikan UI chat satu file (tanpa build step).
- **REQ-F-24** UI memakai SSE streaming, menampilkan chip tool-call
  (nama tool + status ✓/✗), dan daftar sesi dengan buat/hapus.
- **REQ-F-25** UI menyimpan `session_id` di `sessionStorage` dan `api_key`
  (kalau ada) di `sessionStorage` — tidak di `localStorage`.

### Operasional

- **REQ-F-26** `GET /health` mengembalikan `{status, version,
  llm_configured, mcp: {nmcp, intram}}` tanpa memanggil jaringan.
- **REQ-F-27** `GET /api/config` mengembalikan konfigurasi publik
  (base URL, model, daftar server MCP) — tanpa key apa pun.
- **REQ-F-28** Seluruh konfigurasi lewat env (lihat tabel di bawah);
  tidak ada secret di repo, di image, atau di log.

## Non-fungsional

- **REQ-NF-01** Satu binary Rust, image Docker final < 100 MB.
- **REQ-NF-02** Startup < 2 detik (di luar download image).
- **REQ-NF-03** P95 latensi `/health` < 50 ms (tanpa panggilan jaringan).
- **REQ-NF-04** Maksimal `MAX_CONCURRENT_AGENTS` (default 8) agent berjalan
  bersamaan; selebihnya menunggu (bukan gagal diam-diam).
- **REQ-NF-05** Log terstruktur via `tracing`, level lewat `RUST_LOG`.
- **REQ-NF-06** Container jalan sebagai user non-root; port hanya bind
  localhost di compose (`127.0.0.1:8097:8080`); publik hanya via tunnel.
- **REQ-NF-07** Tidak ada data pribadi pengguna yang dikirim ke mana pun
  selain LLM dan MCP server yang dikonfigurasi (lihat BUSINESS_RULES.md).

## Konfigurasi (env)

| Variabel | Default | Wajib |
|---|---|---|
| `HOST` | `0.0.0.0` | — |
| `PORT` | `8080` | — |
| `DATA_DIR` | `./data` | — |
| `RUST_LOG` | `info` | — |
| `LLM_BASE_URL` | `https://clariohub.id/v1` | — |
| `LLM_API_KEY` | _(kosong)_ | Ya (untuk chat) |
| `LLM_MODEL` | `clario/qwen3.8-flash` | — |
| `LLM_MAX_TOKENS` | `2048` | — |
| `MCP_NMCP_URL` | `https://nmcp.i-o.my.id/mcp` | — |
| `MCP_INTRAM_URL` | `https://mcp-rag-intram.nginovasi.id/mcp` | — |
| `MCP_INTRAM_API_KEY` | _(kosong)_ | Ya (untuk INTRAM) |
| `WEBHOOK_TOKEN` | _(kosong = terbuka)_ | Dianjurkan |
| `API_KEY` | _(kosong = terbuka)_ | Dianjurkan |
| `MAX_TOOL_ITERATIONS` | `8` | — |
| `MAX_HISTORY_MESSAGES` | `20` | — |
| `SESSION_TTL_DAYS` | `30` | — |
| `MAX_CONCURRENT_AGENTS` | `8` | — |

## Kriteria penerimaan v0.1

1. `cargo build --release` sukses tanpa warning error; `cargo test` (kalau ada)
   lolos.
2. `docker compose up` -> `GET /health` 200 dengan `llm_configured: true`
   (setelah `.env` diisi).
3. Chat "kereta apa yang lagi jalan di sekitar Semarang?" -> jawaban menyebut
   kereta nyata + chip tool `nmcp__*` terlihat di UI.
4. Chat tanya pengetahuan internal -> chip tool `intram__*` terlihat.
5. Restart container -> sesi lama tetap bisa dibuka dari daftar sesi.
6. Push ke `main` -> GitHub Actions deploy sukses, `/health` di
   `https://webhook.i-o.my.id/health` 200.
