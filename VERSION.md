# VERSION — NUSANTARA Webhook Chat

**Versi saat ini: 0.10.0** (2026-12-12)

## Skema

Semantic Versioning (`MAJOR.MINOR.PATCH`):

- **MAJOR** — perubahan API yang tidak kompatibel (mis. hapus endpoint,
  ubah format respons webhook).
- **MINOR** — fitur baru yang kompatibel (mis. endpoint baru, server MCP
  baru, adapter Telegram).
- **PATCH** — perbaikan bug / perubahan dok tanpa ubah perilaku.

Versi tercatat di tiga tempat yang harus selalu sama:

1. `Cargo.toml` — `version = "0.10.0"`
2. `CHANGELOG.md` — entry `[0.10.0]`
3. File ini — `0.10.0`

## Riwayat

| Versi | Tanggal | Catatan |
|---|---|---|
| 0.10.0 | 2026-12-12 | `tool_start.detail` untuk progres chat; sapaan IntegrasiHub Assistant |
| 0.9.0 | 2026-12-12 | Komoditas dan Kopdes dikeluarkan dari prompt (tool disembunyikan di nmcp v2.3.0) |
| 0.8.0 | 2026-12-12 | Penanda `[[rute:ID]]` di Pantau Mudik: garis rute `plan_trip` di peta (nmcp v2.2.0) |
| 0.7.0 | 2026-12-12 | Pantau Mudik (`/mudik`): prompt profil mudik + tool `mudik_jalur`/`mudik_titik` (nmcp v2.1.0) |
| 0.6.3 | 2026-12-09 | Geoportal 12 layer: jalur kereta api (Relka) di prompt dan `MCP.md`; nmcp v1.7.2 |
| 0.6.2 | 2026-12-09 | Dok: `MCP.md` jumlah sumber data Command Center (40, +VTMS Navidok); nmcp v1.7.1 |
| 0.6.1 | 2026-12-09 | Konteks Command Center: angka layar dijawab dari `ringkasan`; catatan simulasi hanya bila jawaban memakai data simulasi |
| 0.6.0 | 2026-12-09 | Asisten Nusantara Command Center: 7 tool `cc_*` (nmcp v1.7.0), aturan blok [Konteks Command Center] dan penanda aksi `[[…]]` |
| 0.5.3 | 2026-12-08 | Sapaan/pesan pertama: perkenalan kemampuan singkat dari "sumber data" tanpa menyebut nama MCP/API/sistem internal |
| 0.5.2 | 2026-12-08 | Jawaban AKAP menyebut jenis (penumpang/barang) dari tool + PO jujur tidak tersedia dari FMS (nmcp v1.6.3) |
| 0.5.1 | 2026-12-08 | Diagnosis KB INTRAM: `kb_search` 403 di hulu; prompt nama tool eksplisit + bedakan found:false vs ok:false, log tool-call, chip gagal jujur |
| 0.5.0 | 2026-12-08 | Percakapan lanjutan nyambung ke cakupan histori (Kopdes per kabupaten) |
| 0.4.0 | 2026-12-08 | Bus live (4 tool nmcp v1.6.0) + Kopdes ditegaskan dalam cakupan; VERSION.md diselaraskan |
| 0.3.0 | 2026-12-08 | Kopdes masuk cakupan topik (3 tool nmcp v1.5.0) |
| 0.2.1 | 2026-12-07 | Perbaikan UI: parser SSE buang prefix `data:` di tiap baris |
| 0.2.0 | 2026-12-07 | System prompt bisa disesuaikan: file `system-prompt.md` (default prompt IntegrasiHub/DITJEN INTRAM) + override per-request |
| 0.1.0 | 2026-12-07 | Rilis pertama: webhook + chat + SSE + sesi file JSON + 2 MCP + UI contoh + autodeploy |
