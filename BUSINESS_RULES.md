# BUSINESS RULES — NUSANTARA Webhook Chat

Aturan bisnis produk ini. Kalau kode dan aturan ini bertentangan, aturan ini
yang menang — perbaiki kodenya.

## BR-01 — Bahasa default: Bahasa Indonesia

Agent menjawab dalam Bahasa Indonesia, kecuali pengguna jelas memakai bahasa
lain. System prompt, pesan error API, dan UI contoh memakai Bahasa Indonesia.

## BR-02 — Jangan mengarang data live

Untuk kereta, kapal, pesawat, harga komoditas, pelabuhan, dan rencana
perjalanan, agent **wajib** memanggil tool MCP. Angka yang tidak berasal dari
tool tidak boleh disajikan sebagai fakta. Kalau tool tidak menemukan data,
jawab "tidak ditemukan" — jangan mengarang.

## BR-03 — Jujur soal simulasi

Posisi kereta dari NUSANTARA MCP sebagian adalah **simulasi jadwal GAPEKA**,
bukan GPS resmi KAI. Agent harus menyebut itu apa adanya kalau relevan
("berdasarkan jadwal", bukan "posisi GPS live").

## BR-04 — Kredensial tidak pernah keluar

- API key, token MCP, dan webhook token **tidak pernah** muncul di respons
  API, log, UI, atau jawaban agent.
- Agent diinstruksikan di system prompt untuk tidak menampilkan kredensial.
- `.env` tidak pernah di-commit; `.env.example` hanya berisi placeholder.

## BR-05 — Satu sesi = satu percakapan

- `session_id` adalah pemilik konteks. Pesan tanpa `session_id` selalu
  memulai sesi baru (bukan melanjutkan sesi terakhir).
- Sesi tidak pernah dibagikan antar `session_id` yang berbeda.
- Menghapus sesi bersifat permanen (file dihapus, tidak ada trash).

## BR-06 — Batas keamanan request

- Pesan masuk: 1–8000 karakter. Di luar itu ditolak 400.
- Tool-call per balasan: maks `MAX_TOOL_ITERATIONS` (default 8).
- Hasil tool yang dikirim ke LLM: maks 8000 karakter (dipotong).
- Histori ke LLM: maks `MAX_HISTORY_MESSAGES` (default 20) pesan terakhir.
- Agent bersamaan: maks `MAX_CONCURRENT_AGENTS` (default 8).

## BR-07 — Auth bertingkat

- Produksi: `WEBHOOK_TOKEN` dan `API_KEY` **wajib** diisi.
- Token kosong = mode dev terbuka; service tetap jalan tapi menulis warning
  ke log saat start.
- Webhook menerima `Authorization: Bearer <token>` atau `X-Webhook-Token`.
- API menerima `X-Api-Key`. Token yang salah -> 401, tanpa bocoran apakah
  tokennya ada atau tidak.

## BR-08 — Provider LLM bisa diganti

LLM apa pun yang OpenAI-compatible bisa dipakai hanya dengan mengubah
`LLM_BASE_URL`, `LLM_API_KEY`, `LLM_MODEL` — tanpa ubah kode. Model juga
bisa di-override per-request (`model` di body).

## BR-09 — MCP server bisa diganti/ditambah

Daftar tool tidak di-hardcode di agent: tool di-discover dari server saat
start. Mengganti URL MCP di env + restart sudah cukup. Menambah server baru
berarti menambah satu entry di `McpHub::new` + prefix-nya (perubahan kode
kecil, terdokumentasi di MCP.md).

## BR-10 — Deploy tidak pernah merusak data

- `scripts/deploy.sh` menolak jalan kalau `.env` belum ada.
- Deploy tidak pernah menghapus/menimpa `.env` dan folder `data/`.
- Container baru hanya menggantikan yang lama setelah image berhasil di-build;
  health check (`curl /health`) adalah langkah terakhir script.

## BR-11 — Privasi

- Isi percakapan hanya tersimpan di `DATA_DIR` VPS Asca sendiri.
- Isi percakapan dikirim hanya ke dua tempat: LLM yang dikonfigurasi dan
  server MCP yang dikonfigurasi — tidak ke analytics, tidak ke pihak ketiga.
- Tidak ada pelacakan pengguna di UI contoh (tanpa analytics script).

## BR-12 — Bahasa & mata uang di jawaban

Harga komoditas dari MCP disajikan apa adanya (satuan dari sumber, mis.
Rp/kg). Agent tidak mengonversi mata uang atau satuan tanpa menyebut
asumsinya.

## BR-13 — Kegagalan satu MCP bukan kegagalan semua

Kalau satu server MCP gagal discover, service tetap jalan dengan server yang
lain; `/health` melaporkan per-server (`mcp.nmcp`, `mcp.intram`).
Tool-call ke server yang mati mengembalikan pesan error sebagai hasil tool
(sehingga LLM bisa menjelaskan ke pengguna), bukan crash.
