# MCP — NUSANTARA Webhook Chat

Dokumen ini menjelaskan dua server MCP yang dipakai agent: apa isinya,
bagaimana agent berbicara dengan mereka, dan bagaimana menambah server baru.

## Server yang terhubung

| Prefix | Nama | URL | Auth | Status |
|---|---|---|---|---|
| `nmcp` | nusantara-mcp | `https://nmcp.i-o.my.id/mcp` | Tidak ada | Live (v1.6.3) |
| `intram` | mcp-rag-intram | `https://mcp-rag-intram.nginovasi.id/mcp` | `Authorization: Bearer <MCP_INTRAM_API_KEY>` | Live |

Keduanya Streamable HTTP (JSON-RPC 2.0 via `POST`, protocol `2025-03-26`).
URL dan key diatur lewat env (`MCP_NMCP_URL`, `MCP_INTRAM_URL`,
`MCP_INTRAM_API_KEY`) — lihat REQUIREMENTS.md.

## NUSANTARA MCP (nmcp) — 26 tool

Sejak `nusantara-mcp v2.3.0` 9 tool komoditas dan Kopdes (dicoret di
tabel) disembunyikan: tidak muncul di `tools/list` dan tidak disebut di
`system-prompt.md`. Kodenya masih ada di nmcp (`server::HIDDEN`).

Diverifikasi live 2026-12-08 via `tools/list` (server `nusantara-mcp v1.6.3`);
7 tool `cc_*` ditambahkan di `nusantara-mcp v1.7.0`; 2 tool `mudik_*` di
`nusantara-mcp v2.1.0` (diuji lokal 2026-12-12 ke djitm produksi, belum
di-deploy). Sejak 11 Des 2026 endpoint data djitm butuh cookie sesi peta;
nmcp v2.1.0 mengambilnya sendiri (live v1.7.3 mendapat 401 untuk `cc_*`
selain On Call sampai v2.1.0 di-deploy). Sejak `nusantara-mcp v2.2.0`
`plan_trip` memberi `rute_id` per perjalanan; geometrinya diambil djitm
lewat `GET /rute/{id}` untuk penanda `[[rute:ID]]` di `/mudik`.
Tool transportasi & komoditas Indonesia:

| Tool | Kegunaan |
|---|---|
| `get_ships` | Kapal live (posisi AIS/simulasi) |
| `get_planes` | Pesawat live |
| `get_ports` | Daftar pelabuhan |
| `get_airports` | Daftar bandara |
| `search_trains` | Cari kereta dari jadwal GAPEKA |
| `get_train` | Detail satu kereta + jadwal |
| `get_live_trains` / `get_live_train` | Kereta dengan GPS live (168Railway) |
| `plan_trip` | Rencana perjalanan multi-moda (MOTIS); tiap perjalanan membawa `rute_id` (2 jam, v2.2.0) |
| `geocode_place` | Geocode tempat (MOTIS → Photon → Nominatim) |
| ~~`search_food_prices`~~ | Disembunyikan sejak nmcp v2.3.0. Harga pangan, 223 pasar WFP |
| ~~`search_minerals`~~ | Disembunyikan sejak nmcp v2.3.0. Data mineral, 2.509 entri |
| ~~`search_fishing_ports`~~ | Disembunyikan sejak nmcp v2.3.0. Pelabuhan perikanan, 538 entri |
| ~~`search_commodity_datasets`~~ | Disembunyikan sejak nmcp v2.3.0. Dataset komoditas, 79 entri |
| ~~`commodity_polygons`~~ | Disembunyikan sejak nmcp v2.3.0. Poligon komoditas (ArcGIS, live) |
| ~~`commodity_summary`~~ | Disembunyikan sejak nmcp v2.3.0. Ringkasan komoditas satu tempat |
| ~~`search_kopdes`~~ | Disembunyikan sejak nmcp v2.3.0. Cari Koperasi Desa Merah Putih (nama/desa/kecamatan/kabupaten/provinsi) |
| ~~`kopdes_summary`~~ | Disembunyikan sejak nmcp v2.3.0. Rekap Kopdes: nasional, atau satu provinsi/kabupaten/kecamatan (total, beroperasi, total omzet + transaksi) |
| ~~`kopdes_near`~~ | Disembunyikan sejak nmcp v2.3.0. Kopdes terdekat dari koordinat |
| `list_bus_services` | 5 layanan bus live MitraDarat FMS (BRT, Teman Bus, KSPN, Perintis, AKAP) |
| `list_bus_koridor` / `bus_routes` | Daftar koridor (rute) satu layanan bus |
| `get_live_buses` | Posisi GPS live bus satu koridor (BRT/Teman Bus/KSPN/Perintis) |
| `get_live_akap` | Posisi GPS live bus AKAP se-Indonesia (bbox + filter plat/jenis/PO); hasil menyertakan `jenis`/`jenis_label` (AKAP penumpang atau Barang) dan `po` (selalu null — FMS tidak menyediakan nama PO/perusahaan) |
| `nearest_transit` | Stasiun/halte/pelabuhan/bandara terdekat |
| `nusantara_status` | Status backend NUSANTARA |
| `cc_news` | Berita transportasi/logistik Command Center (23 feed) |
| `cc_weather` | Cuaca saat ini (Open-Meteo) di satu koordinat |
| `cc_geoportal_layers` / `cc_geoportal_features` | Layer Geoportal Kemenhub (12 per 2026-12-09, termasuk jalur kereta api) dan fiturnya dalam bbox |
| `cc_data_sources` | Status semua sumber data Command Center (40 per 2026-12-09, termasuk VTMS Navidok) + atribusi |
| `cc_oncall_network` | On Call · Jaringan Distribusi (snapshot publik) |
| `cc_guide` | Panduan fitur, metrik, status, kesegaran data Command Center |
| `mudik_jalur` | Jalur mudik Pantau Mudik (Kemenhub/Ditjen Hubdat): asal-tujuan, waktu tempuh, jarak, titik awal/akhir, bbox, jumlah titik layanan per kategori |
| `mudik_titik` | Titik layanan mudik (posko, rest area, terminal, bengkel siaga, rawan kecelakaan, buffer zone, SPBU, SPKLU): rekap, atau cari per nama/kategori/jalur/terdekat |

Catatan data: jadwal kereta dari GAPEKA (simulasi); harga pangan terakhir
2026-11-15 (data WFP); tarif selalu null (GTFS tidak punya data tarif).
Kopdes: snapshot SIMKOPDES 13 Agu 2026 (83.308 kopdes, 38 provinsi); titik
portal = posisi desa (bukan lokasi gerai), hanya 1.039 titik gerai asli.
Bus live: MitraDarat FMS via backend NUSANTARA `/api/bus/*`; koordinat
sudah dikoreksi backend (lat/lon BRT & Teman Bus yang tertukar di API
mentah sudah diperbaiki); hasil kosong / "Data Not Found" berarti tidak
ada bus yang sedang live — normal, bukan error. AKAP: `jenis` dari FMS
(AKAP penumpang / Barang); nama PO/perusahaan tidak disediakan FMS
(`po: null`) — agent wajib jujur tidak tersedia, tidak menebak dari plat.

## INTRAM RAG MCP (intram)

Server RAG basis pengetahuan internal (NGINOVASI), 2 tool ter-discover
live 2026-12-08:

| Tool | Kegunaan |
|---|---|
| `kb_search` | Pencarian semantik isi dokumen (`query`, opsional `top_k`/`min_score`) |
| `kb_list_documents` | Daftar dokumen sumber + status indexing (`limit`) |

**Masalah diketahui (2026-12-08):** `kb_search` selalu membalas payload
`{"ok":false,"error":"403 Forbidden"}` — 10/10 panggilan di sesi chat
tersimpan dan panggilan JSON-RPC langsung dari VPS — padahal key valid
(tanpa key server membalas 401) dan `kb_list_documents` berhasil
(9 dokumen, semua terindeks). Kegagalan ada di hulu server KB (diduga
provider embedding/vektor atau scope key pencarian), bukan di client
webhook ini. Sampai admin server INTRAM memperbaikinya, agent menjawab
jujur bahwa penelusuran isi KB tidak dapat diakses dan menawarkan daftar
dokumen; isi dokumen tidak dikarang.

## Cara agent memanggil MCP

1. **Discover** (saat start, di background; ulang via `GET /api/mcp/tools`
   kalau cache kosong): `initialize` -> `notifications/initialized` ->
   `tools/list` per server.
2. **Ekspos ke LLM** sebagai function OpenAI dengan nama qualified:
   `nmcp__get_live_trains`, `intram__<nama-tool>`. Skema input diambil
   langsung dari `inputSchema` tool.
3. **Route**: prefix sebelum `__` menentukan server; nama asli (tanpa
   prefix) yang dikirim di `tools/call`.
4. **Hasil**: `result.content[]` (bagian `text`) digabung; dicoba parse
   sebagai JSON, kalau gagal dibungkus `{"text": …}`; dipotong 8000 karakter
   sebelum masuk ke histori LLM.

## Menambah server MCP baru

1. Tambah env: `MCP_<NAMA>_URL` (+ `MCP_<NAMA>_API_KEY` kalau butuh auth).
2. Tambah satu entry di `McpHub::new` (`src/mcp.rs`) dengan `prefix` baru.
3. Restart. Tool baru otomatis muncul di `GET /api/mcp/tools` dan bisa
   dipakai LLM tanpa perubahan lain.

## Error handling

- Server gagal discover: di-skip + warning di log; server lain tetap jalan.
- `tools/call` gagal: hasilnya berupa pesan error sebagai isi tool message,
  sehingga LLM bisa menjelaskan ke pengguna (BR-13).
- Payload gagal terstruktur (`{"ok":false,...}` / `isError`) dari server
  MCP dicatat sebagai warning di log (server, tool, durasi, error ringkas)
  dan chip tool UI menandainya gagal — tidak lagi tertelan diam-diam.
- Respons non-JSON / HTTP error: error dipotong 300 karakter pertama dan
  dilaporkan sebagai `anyhow` error (tanpa membocorkan body panjang/key).

## Keamanan

- Key INTRAM hanya dikirim sebagai header `Authorization` ke host
  `mcp-rag-intram.nginovasi.id` — tidak pernah ke host lain, tidak pernah
  masuk log (log hanya mencatat prefix server + nama method).
- Jangan tempel key MCP di chat, issue, atau file repo. Key yang pernah
  ditempel di chat harus di-rotate di dashboard provider.
