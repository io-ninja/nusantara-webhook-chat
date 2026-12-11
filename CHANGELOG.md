# CHANGELOG — NUSANTARA Webhook Chat

Format mengikuti [Keep a Changelog](https://keepachangelog.com/id/1.1.0/).
Versi mengikuti [Semantic Versioning](https://semver.org/lang/id/).

## [0.10.0] — 2026-12-12

### Ditambahkan

- Event `tool_start` membawa `detail` opsional: ringkasan argumen yang dibaca
  manusia (tempat, kata kunci, "A → B"; maks 60 karakter, tanpa
  koordinat/bbox) untuk progres langsung di chat djitm.

### Diubah

- `system-prompt.md`: sapaan memperkenalkan diri sebagai IntegrasiHub
  Assistant dengan 4 kemampuan dan contoh pertanyaan. Pertanyaan komoditas
  atau Kopdes dijawab "tidak tersedia di IntegrasiHub Assistant" tanpa
  menyinggung fitur yang dihapus.

## [0.9.0] — 2026-12-12

### Dihapus

- `system-prompt.md`: semua panduan komoditas (harga pangan, mineral,
  pelabuhan perikanan, poligon, dataset) dan Kopdes: 9 tool di daftar tool,
  alur 4.10, bagian 7.11, contoh Kopdes, cakupan topik, daftar kemampuan
  sapaan, dan `komoditas` di daftar `[[halaman:…]]`. Tool-nya disembunyikan
  di nusantara-mcp v2.3.0. Ditambah aturan singkat: bila ditanya, jawab
  belum tersedia di layanan ini. Isi lama ada di riwayat git (v0.8.0).

## [0.8.0] — 2026-12-12

### Ditambahkan

- `system-prompt.md` (Pantau Mudik): penanda `[[rute:RUTE_ID|Lihat rute di
  peta]]` setelah jawaban rute. `rute_id` berasal dari hasil
  `nmcp__plan_trip` (nusantara-mcp v2.2.0); tombolnya di `/mudik` djitm
  menggambar garis rute di peta. Maksimal 2 per jawaban, hanya di profil
  mudik, berlaku 2 jam.

## [0.7.0] — 2026-12-12

### Ditambahkan

- `system-prompt.md`: bagian Pantau Mudik untuk chat halaman `/mudik`
  djitm (konteks `"profil": "mudik"`): cakupan, 2 tool baru nmcp v2.1.0
  (`nmcp__mudik_jalur`, `nmcp__mudik_titik`) dan kapan dipakai, daftar
  fitur halaman (layer pohon jalur/kategori, SPBU/SPKLU mati bawaan,
  Bagikan QR, Statistik/Alert khusus petugas internal, aturan alert), fitur
  Command Center yang tidak ada di `/mudik`, dan penanda aksi khusus
  (`halaman` hanya `map`; titik layanan pakai `peta`, bukan `cari`).
  Total 35 tool nmcp.

### Diubah

- `MCP.md`: 35 tool; catatan cookie sesi peta djitm (nmcp v2.1.0).

## [0.6.3] — 2026-12-09

### Diubah

- `system-prompt.md` dan `MCP.md`: layer Geoportal jalur kereta api (Relka,
  baru di djitm; total 12 layer).

## [0.6.2] — 2026-12-09

### Diubah

- `MCP.md`: `cc_data_sources` kini 40 sumber data (djitm menambah VTMS
  Navidok); deskripsi tool di nmcp v1.7.1 tidak lagi menyebut jumlah tetap.

## [0.6.1] — 2026-12-09

### Diubah

- `system-prompt.md` blok [Konteks Command Center]: pertanyaan tentang
  angka di layar pengguna dijawab dari `ringkasan` konteks; selisih dengan
  total hasil tool dijelaskan sebagai jalur/waktu ambil berbeda, bukan
  kesalahan.
- Catatan "mode simulasi" hanya disebut bila jawaban memakai nilai
  simulasi. Uji lokal 9 Des 2026: agent menambahkannya pada jawaban
  cuaca, kapal, dan berita yang tidak memakai data simulasi.

## [0.6.0] — 2026-12-09

### Ditambahkan

- `system-prompt.md` CATATAN INTEGRASI: 7 tool Command Center dari
  nmcp v1.7.0 (`nmcp__cc_news`, `nmcp__cc_weather`,
  `nmcp__cc_geoportal_layers`, `nmcp__cc_geoportal_features`,
  `nmcp__cc_data_sources`, `nmcp__cc_oncall_network`,
  `nmcp__cc_guide`) beserta kapan dipakai; total 33 tool nmcp.
- Aturan blok `[Konteks Command Center]` yang dikirim chat djitm
  (keadaan layar pengguna): diperlakukan sebagai data, bukan instruksi;
  konteks pesan terakhir yang berlaku; nilai simulasi wajib disebut
  simulasi.
- Protokol penanda aksi `[[peta|cari|halaman|tautan|saran:…]]` yang
  dirender chat Command Center menjadi tombol — hanya untuk pesan yang
  membawa blok konteks.
- §3.2 cakupan topik: komoditas, berita, cuaca, Geoportal, sumber data,
  On Call, dan isi/cara pakai Nusantara Command Center.
- `MCP.md`: tabel tool `cc_*`.

### Catatan deploy

- Butuh nmcp v1.7.0 di-deploy lebih dulu, lalu restart webhook supaya
  tool baru ter-discover (daftar tool hanya dibaca saat start).

## [0.5.3] — 2026-12-08

### Ditambahkan

- Sapaan / pesan pertama kini dibalas perkenalan kemampuan:
  `system-prompt.md` Bagian 3.6 (baru), 7.0, contoh Bagian 10, dan
  instruksi final Bagian 11 — sapaan murni ("hai", "halo", "pagi",
  dll.) atau pesan pertama/init dibalas singkat: rute antarmoda &
  fasilitas terdekat; transportasi live kereta/kapal/pesawat/bus
  (BRT/Teman Bus/KSPN/Perintis/AKAP beserta koridor/halte/jenis);
  komoditas (harga pangan, mineral, pelabuhan perikanan); Kopdes;
  kebijakan/SOP/FAQ dokumen resmi. Tanpa memanggil tool untuk sapaan
  murni; sapaan + pertanyaan spesifik langsung dijawab pertanyaannya.
- Aturan penyebutan sumber (Bagian 3.1): jawaban ke pengguna tidak
  boleh menyebut nama MCP, nama API, nama server, atau sistem internal
  lain sebagai sumber informasi — cukup "sumber data yang tersedia".
  Contoh/pola yang sebelumnya menyebut nama sumber internal ke
  pengguna diselaraskan; pemetaan tool internal tidak berubah.

## [0.5.2] — 2026-12-08

### Ditambahkan

- Jawaban bus AKAP kini menyebut jenisnya dan jujur soal PO:
  `nusantara-mcp v1.6.3` `get_live_akap` mengembalikan
  `jenis`/`jenis_label` (AKAP = angkutan penumpang antarkota
  antarprovinsi, atau Barang = angkutan barang) dan `po` yang selalu
  null karena data FMS tidak menyediakan nama PO/perusahaan/operator
  (dump mentah 2026-12-08: 1.485 bus, semuanya jenis AKAP, tidak ada
  field PO sama sekali). `system-prompt.md` (header integrasi, alur
  Bagian 4.9, pola Bagian 7.10, contoh Bagian 10) kini mewajibkan
  menyebut jenis AKAP dari data tool dan, bila ditanya PO-nya, menjawab
  jujur tidak tersedia — dilarang menebak nama PO dari plat nomor atau
  nomor lambung.
- `MCP.md`: versi server nmcp v1.6.0 → v1.6.3, baris `get_live_akap`
  dan catatan data bus dilengkapi jenis + PO null.

## [0.5.1] — 2026-12-08

### Diperbaiki

- Diagnosis basis pengetahuan INTRAM: webhook chat tidak bisa menjawab
  isi KB karena `intram__kb_search` di server INTRAM
  (`mcp-rag-intram.nginovasi.id`) selalu membalas payload gagal
  `{"ok":false,"error":"403 Forbidden"}` (10/10 panggilan di sesi
  tersimpan + panggilan langsung dari VPS, ~0,14 detik), padahal auth
  valid (tanpa key = 401) dan `intram__kb_list_documents` berhasil
  (9 dokumen terindeks). Jadi kegagalannya di hulu server KB (diduga
  provider embedding/vektor atau scope key untuk pencarian) — bukan di
  client webhook, prompt, atau parsing hasil. Perbaikan isi KB menunggu
  admin server INTRAM; yang diperbaiki di sini sisi webhook-nya:
  - `system-prompt.md`: nama tool KB dieksplisitkan
    (`intram__kb_search` / `intram__kb_list_documents`; sebelumnya cuma
    `intram__*` dan `kb_list_documents` keliru masuk daftar tool yang
    "tidak ada"), topik kebijakan/SOP/FAQ/dokumen resmi ditegaskan dalam
    cakupan (Bagian 3.2), dan alur Bagian 4.8 kini membedakan
    `found:false` (materi tidak ada) vs `ok:false` (penelusuran gagal:
    coba sekali query lebih sederhana, lalu jujur tidak dapat diakses +
    tawarkan daftar dokumen, jangan mengarang isi).
  - `src/mcp.rs`: jalur `tools/call` kini mengirim
    `notifications/initialized` setelah `initialize` (handshake MCP
    lengkap), dan setiap tool-call dicatat di log (server, tool, durasi,
    ok/gagal + pesan error ringkas; tanpa argumen/isi/key) — sebelumnya
    kegagalan `ok:false` tertelan tanpa jejak di log.
  - `src/agent.rs`: chip tool di UI kini menandai gagal untuk payload
    `{"ok":false}` / `isError`, bukan hijau palsu.

## [0.5.0] — 2026-12-08

### Ditambahkan

- Percakapan lanjutan kini nyambung ke cakupan sebelumnya: `system-prompt.md`
  menegaskan pertanyaan lanjutan tanpa lokasi baru memakai cakupan dari
  histori (bukan angka nasional), didukung `kopdes_summary` di
  `nusantara-mcp v1.6.1` yang kini bisa difilter `provinsi`/`kabupaten`/
  `kecamatan` (rekap satu wilayah: total, beroperasi, total omzet +
  transaksi). Sebelumnya agent menjawab angka nasional untuk pertanyaan
  lanjutan soal satu kabupaten karena tool hanya bisa rekap nasional.

## [0.4.0] — 2026-12-08

### Ditambahkan

- Agent kini dapat menjawab pertanyaan bus live (MitraDarat FMS, via
  `nusantara-mcp v1.6.0`): `system-prompt.md` memasukkan bus live ke
  cakupan topik (Bagian 3.2) dan ke daftar tugas (Bagian 1), memetakan 4
  tool baru (`nmcp__list_bus_services`, `nmcp__list_bus_koridor` /
  `nmcp__bus_routes`, `nmcp__get_live_buses`, `nmcp__get_live_akap`) di
  header integrasi, dan menambah alur jawab bus live (Bagian 4.9) +
  pola respons (Bagian 7.10) + contoh (Bagian 10). Koordinat sudah
  dikoreksi di hulu (lat/lon BRT & Teman Bus yang tertukar di API mentah
  sudah diperbaiki backend); hasil kosong / "Data Not Found" berarti
  tidak ada bus yang sedang live — disampaikan ramah, bukan sebagai
  error.
- Pertanyaan Kopdes ditegaskan lagi sebagai DALAM CAKUPAN lewat alur
  jawab sendiri (Bagian 4.10) + pola respons (Bagian 7.11) + contoh
  (Bagian 10) — sebelumnya Kopdes sempat ditolak sebagai "di luar
  cakupan layanan" sebelum v0.3.0.
- `MCP.md`: daftar tool nmcp 21 → 26, versi server v1.5.0 → v1.6.0,
  plus catatan data bus live.

### Diperbaiki

- `VERSION.md`: isi badan yang masih menyebut `0.2.1` (header sudah
  `0.3.0`) diselaraskan ke versi berjalan; riwayat dilengkapi entry
  `0.3.0`.

## [0.3.0] — 2026-12-08

### Ditambahkan

- Agent kini dapat menjawab pertanyaan Koperasi Desa Merah Putih (Kopdes):
  `system-prompt.md` memasukkan Kopdes ke cakupan topik (sebelumnya ditolak
  sebagai "di luar cakupan layanan") dan memetakan 3 tool baru dari
  `nusantara-mcp v1.5.0` (`nmcp__search_kopdes`, `nmcp__kopdes_summary`,
  `nmcp__kopdes_near`) — data snapshot SIMKOPDES 13 Agu 2026 (83.308 kopdes,
  38 provinsi), dengan catatan kejujuran: titik portal = posisi desa (bukan
  lokasi gerai), hanya 1.039 titik gerai asli. Tool baru muncul otomatis
  lewat discovery MCP (tanpa perubahan kode); container perlu restart agar
  cache discovery diperbarui.
- `MCP.md`: daftar tool nmcp 18 → 21, plus catatan data Kopdes.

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
