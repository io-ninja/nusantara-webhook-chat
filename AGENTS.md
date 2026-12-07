# AGENTS.md — NUSANTARA Webhook Chat

Panduan operasional buat agent (Uy / Hermes / OMP) yang ngerjain repo ini.
Baca ini dulu sebelum ngubah apa pun. Aturan produk ada di
BUSINESS_RULES.md; arsitektur di ARCHITECTURE.md; endpoint di API.md.

## Proyek ini apa

Webhook AI agent (Rust, axum): menerima pesan lewat `POST /webhook` atau
`/api/chat`, menjalankan agent loop LLM <-> MCP (NUSANTARA + INTRAM RAG),
mengembalikan jawaban. Sesi chat tersimpan sebagai file JSON. UI contoh
satu file HTML di `web/index.html` (di-embed ke binary, disajikan dari `/`).

- Repo: https://github.com/io-ninja/nusantara-webhook-chat
- Live: https://webhook.i-o.my.id (VPS `uy`, port 8097, tunnel `uy`)
- Stack: Rust stabil terbaru (Cargo.lock butuh rustc ≥ 1.89 — jangan pin
  base image ke 1.85, lihat komentar di Dockerfile), axum 0.8, tokio,
  reqwest (rustls), serde.

## Perintah

```bash
cp .env.example .env   # isi LLM_API_KEY + MCP_INTRAM_API_KEY
cargo run              # dev di :8080
cargo build --release  # binary di target/release/nusantara-webhook-chat
cargo fmt && cargo clippy -- -D warnings

docker compose up -d --build   # lokal di 127.0.0.1:8097
curl http://127.0.0.1:8097/health
```

## Peta file

| Lokasi | Isi |
|---|---|
| `src/main.rs` | Bootstrap + serve |
| `src/config.rs` | Env var + default |
| `src/routes.rs` | Endpoint HTTP + auth + SSE |
| `src/agent.rs` | Agent loop + system prompt |
| `src/llm.rs` | Client LLM OpenAI-compatible |
| `src/mcp.rs` | Client MCP hand-rolled (JSON-RPC) |
| `src/session.rs` | Session store file JSON |
| `src/state.rs` | State bersama |
| `web/index.html` | UI chat contoh |
| `Dockerfile`, `docker-compose.yml` | Image + service |
| `.github/workflows/deploy.yml` | Autodeploy ke VPS |
| `scripts/deploy.sh` | Deploy di VPS (pull → build → run → health) |
| `scripts/setup-deploy-key.sh` | Buat deploy key GitHub Actions (sekali, di VPS) |
| `*.md` (10 file) | Dokumentasi produk — jaga tetap sinkron dengan kode |

## Aturan main

- **Jangan tempel secret di chat, file, atau commit.** Key hanya lewat
  `.env` (di `.gitignore`) atau GitHub Secrets. Key yang pernah ditempel di
  chat = sudah bocor → suruh Asca rotate di dashboard provider.
- **Jangan ubah perilaku tanpa ubah doknya.** Kalau endpoint/env/aturan
  berubah, update API.md / REQUIREMENTS.md / BUSINESS_RULES.md di commit
  yang sama.
- **Deploy = `main` saja.** Workflow hanya jalan di push ke `main`.
  Jangan push langsung ke `main` tanpa build lokal yang lolos.
- **Jangan sentuh `.env` dan `data/` di VPS.** Deploy script menolak jalan
  kalau `.env` belum ada dan tidak pernah menimpanya.
- **Satu instance, satu `DATA_DIR`.** Jangan jalankan dua instance dengan
  folder data yang sama (tanpa lock).
- Setelah perubahan: `cargo build`, `curl /health`, dan satu chat end-to-end
  (cek chip tool di UI) sebelum bilang selesai.

## Fakta deploy (VPS `uy`)

- VPS: Ubuntu, IP 43.159.43.206, user `ubuntu`; akses Uy lewat egress-proxy
  + helper `~/workspace/colab-cli/vps.py`.
- App dir: `~/apps/nusantara-webhook-chat/` (clone repo + `.env` + `data/`).
- Container: `nerdctl`, nama `nusantara-webhook-chat`,
  `-p 127.0.0.1:8097:8080`, `--env-file .env`, volume `./data:/app/data`.
  **Setelah edit `.env` JANGAN `nerdctl restart`: restart TIDAK membaca
  ulang `--env-file` — container jalan dengan env lama. Selalu recreate
  (`nerdctl stop` + `rm` + `run`, atau `bash scripts/deploy.sh`).**
  Kejadian 2026-12-07: Asca isi `.env` + restart, key tetap kosong
  sampai Uy recreate manual; setelah recreate `llm_configured:true`,
  `intram:true`, 20 tool ter-discover.
- Tunnel Cloudflare `uy` (id `7ee3123f-d3a7-438a-aa5b-54f924361823`):
  ingress `webhook.i-o.my.id` → `http://localhost:8097`;
  DNS CNAME `webhook` → `<tunnel-id>.cfargotunnel.com` (proxied).
- Port 8097: 8094 = NUSANTARA backend, 8096 = NUSANTARA MCP (jangan bentrok).
- GitHub Actions secrets: `VPS_HOST`, `VPS_USER`, `VPS_SSH_KEY`
  (dibuat dengan `scripts/setup-deploy-key.sh` di VPS).

## Masalah yang diketahui (v0.1)

1. MCP `initialize` diulang setiap tool-call (stateless; ~1 RTT ekstra).
2. File I/O sesi blocking di handler async (file kecil, dampak minimal).
3. Tanpa rate limit, tanpa HMAC webhook, CORS permissive.
4. Pembersihan sesi kedaluwarsa belum otomatis.
5. UI contoh: markdown sangat minimal (bold + code saja).
