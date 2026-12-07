# PRD — NUSANTARA Webhook Chat

| Field | Isi |
|---|---|
| Produk | NUSANTARA Webhook Chat |
| Versi | 0.1.0 |
| Tanggal | 2026-12-07 |
| Repo | https://github.com/io-ninja/nusantara-webhook-chat |
| Live | https://webhook.i-o.my.id |
| Pemilik | Asca (io-ninja) |

## 1. Masalah

Asca sudah punya dua MCP server yang jalan:

1. **NUSANTARA MCP** (`https://nmcp.i-o.my.id`) — 18 tool data live Indonesia:
   kereta, kapal, pesawat, komoditas, transit, dan rencana perjalanan.
2. **INTRAM RAG MCP** (`https://mcp-rag-intram.nginovasi.id`) — basis
   pengetahuan internal (RAG), butuh API key.

Tapi keduanya hanya bisa dipakai dari dalam agent (Muse/Hermes/agy). Tidak ada
cara bagi sistem luar — Telegram, WhatsApp, website, atau layanan lain — untuk
mengirim satu pertanyaan dan mendapat jawaban AI yang sudah diperkaya data
live dari kedua MCP tersebut.

## 2. Tujuan

Bangun **webhook AI agent**: satu service HTTP yang menerima pesan (webhook),
menjalankan agent loop (LLM + tool-call ke MCP), dan mengembalikan jawaban.
Service ini harus:

1. **Dinamis** — LLM bisa diganti (base URL / key / model lewat env), MCP
   server bisa diganti/ditambah tanpa ubah kode (discovery otomatis).
2. **Bisa dipasang di mana saja** — satu binary Rust, satu container Docker,
   konfigurasi penuh lewat env.
3. **Punya sesi chat** — percakapan tersimpan per sesi, bisa dilanjutkan.
4. **Punya UI contoh** — halaman chat yang langsung bisa dibuka dan dipakai,
   supaya integrasi lain tinggal meniru pola request-nya.
5. **Auto-deploy** — push ke `main` otomatis deploy ke VPS `uy` lewat
   GitHub Actions.

## 3. Pengguna

| Pengguna | Kebutuhan |
|---|---|
| Asca (pemilik) | Tanya data live lewat chat; integrasikan agent ke channel lain |
| Sistem luar (Telegram bot, WA, website) | POST pesan ke `/webhook`, terima jawaban JSON |
| Developer lain / agent lain | Baca API.md, pakai endpoint yang sama |

## 4. Ruang lingkup v0.1

### Masuk

- Webhook generik `POST /webhook` dan `POST /webhook/:source`.
- Chat JSON `POST /api/chat` dan streaming SSE `POST /api/chat/stream`.
- Session CRUD (`/api/sessions`) dengan penyimpanan file JSON.
- Agent loop LLM <-> MCP (maks 8 iterasi tool per balasan).
- Discovery tool MCP otomatis saat start + refresh.
- UI chat contoh (satu file HTML, neo-brutalism, streaming, daftar sesi).
- Dockerfile + docker-compose + GitHub Actions autodeploy ke VPS `uy`.
- Tunnel Cloudflare `webhook.i-o.my.id` -> VPS port 8097.

### Tidak masuk (lihat TASKS.md untuk backlog)

- Adapter khusus Telegram/WhatsApp (webhook generik sudah cukup untuk v0.1;
  adapter adalah wrapper tipis di atas `/webhook`).
- Auth HMAC webhook, rate limiting per-client, dan multi-user.
- Database (SQLite/Postgres) — sesi masih file JSON.
- Dashboard admin / analytics biaya.
- RAG lokal (RAG sudah disediakan server INTRAM).

## 5. Pengalaman pengguna (UI contoh)

- Buka `https://webhook.i-o.my.id` -> langsung chat, tanpa login.
- Sesi tersimpan di `sessionStorage` browser (satu tab = satu sesi) dan di
  server (file JSON) sehingga bisa dibuka lagi dari daftar sesi.
- Saat agent memanggil tool, muncul chip `⚙ nmcp__get_live_trains…` yang
  berubah jadi ✓/✗ — pengguna melihat agent sedang kerja, bukan diam.
- Jawaban di-stream token demi token (SSE), bukan menunggu sampai selesai.
- Bahasa default jawaban: Bahasa Indonesia.

## 6. Kriteria sukses

1. `POST /webhook {"message":"kereta apa yang sedang jalan di Daop 4?"}` —
   jawaban menyebut kereta nyata dari MCP, < 30 detik.
2. `GET /health` — 200, `llm_configured: true`, `mcp.nmcp: true`,
   `mcp.intram: true`.
3. Push ke `main` — container baru jalan di VPS < 5 menit, tanpa sentuh `.env`.
4. Restart container — sesi chat lama tetap bisa dibuka (persistensi file).
5. Ganti `LLM_MODEL` di `.env` + restart — model baru dipakai tanpa ubah kode.

## 7. Keputusan stack

**Rust (axum + tokio + reqwest).** Alternatif yang dipertimbangkan:

| Opsi | Plus | Minus |
|---|---|---|
| **Rust (dipilih)** | Satu binary statis, image ~30 MB, startup < 1 dtk, RAM kecil, type-safe untuk kontrak JSON-RPC/LLM | Menulis SSE + JSON-RPC manual lebih panjang |
| TypeScript (Fastify + MCP SDK) | Ekosistem MCP paling matang, paling cepat nulis | Runtime Node lebih berat; satu lagi runtime di VPS |
| Python (FastAPI) | Prototyping tercepat, cocok dengan proxy NUSANTARA | Image & RAM lebih besar; manajemen dep di container lebih rapuh |

Rust dipilih karena service ini kecil, long-running, dan VPS sudah padat —
biaya runtime yang minim lebih berharga daripada kecepatan nulis awal.
MCP client sengaja hand-rolled (tanpa rmcp SDK): hanya butuh 3 method
(`initialize`, `tools/list`, `tools/call`) dan header auth per-server jadi
eksplisit, tanpa bergantung pada API SDK yang cepat berubah.
