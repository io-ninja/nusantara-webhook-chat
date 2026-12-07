# MCP — NUSANTARA Webhook Chat

Dokumen ini menjelaskan dua server MCP yang dipakai agent: apa isinya,
bagaimana agent berbicara dengan mereka, dan bagaimana menambah server baru.

## Server yang terhubung

| Prefix | Nama | URL | Auth | Status |
|---|---|---|---|---|
| `nmcp` | nusantara-mcp | `https://nmcp.i-o.my.id/mcp` | Tidak ada | Live (v1.4.0) |
| `intram` | mcp-rag-intram | `https://mcp-rag-intram.nginovasi.id/mcp` | `Authorization: Bearer <MCP_INTRAM_API_KEY>` | Live |

Keduanya Streamable HTTP (JSON-RPC 2.0 via `POST`, protocol `2025-03-26`).
URL dan key diatur lewat env (`MCP_NMCP_URL`, `MCP_INTRAM_URL`,
`MCP_INTRAM_API_KEY`) — lihat REQUIREMENTS.md.

## NUSANTARA MCP (nmcp) — 18 tool

Diverifikasi live 2026-12-07 via `tools/list` (server `nusantara-mcp v1.4.0`).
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
| `plan_trip` | Rencana perjalanan multi-moda (MOTIS) |
| `geocode_place` | Geocode tempat (MOTIS → Photon → Nominatim) |
| `search_food_prices` | Harga pangan, 223 pasar WFP |
| `search_minerals` | Data mineral, 2.509 entri |
| `search_fishing_ports` | Pelabuhan perikanan, 538 entri |
| `search_commodity_datasets` | Dataset komoditas, 79 entri |
| `commodity_polygons` | Poligon komoditas (ArcGIS, live) |
| `commodity_summary` | Ringkasan komoditas satu tempat |
| `nearest_transit` | Stasiun/halte/pelabuhan/bandara terdekat |
| `nusantara_status` | Status backend NUSANTARA |

Catatan data: jadwal kereta dari GAPEKA (simulasi); harga pangan terakhir
2026-11-15 (data WFP); tarif selalu null (GTFS tidak punya data tarif).

## INTRAM RAG MCP (intram)

Server RAG basis pengetahuan internal (NGINOVASI). Tool-nya **tidak
di-hardcode** di dokumen ini: agent men-discover daftar tool saat start
(`GET /api/mcp/tools` menampilkan hasil discovery). Alasannya: tool RAG
bisa berubah tanpa pemberitahuan, dan discovery adalah sumber kebenaran.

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
- Respons non-JSON / HTTP error: error dipotong 300 karakter pertama dan
  dilaporkan sebagai `anyhow` error (tanpa membocorkan body panjang/key).

## Keamanan

- Key INTRAM hanya dikirim sebagai header `Authorization` ke host
  `mcp-rag-intram.nginovasi.id` — tidak pernah ke host lain, tidak pernah
  masuk log (log hanya mencatat prefix server + nama method).
- Jangan tempel key MCP di chat, issue, atau file repo. Key yang pernah
  ditempel di chat harus di-rotate di dashboard provider.
