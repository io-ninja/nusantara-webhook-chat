# VERSION — NUSANTARA Webhook Chat

**Versi saat ini: 0.2.1** (2026-12-07)

## Skema

Semantic Versioning (`MAJOR.MINOR.PATCH`):

- **MAJOR** — perubahan API yang tidak kompatibel (mis. hapus endpoint,
  ubah format respons webhook).
- **MINOR** — fitur baru yang kompatibel (mis. endpoint baru, server MCP
  baru, adapter Telegram).
- **PATCH** — perbaikan bug / perubahan dok tanpa ubah perilaku.

Versi tercatat di tiga tempat yang harus selalu sama:

1. `Cargo.toml` — `version = "0.2.1"`
2. `CHANGELOG.md` — entry `[0.2.1]`
3. File ini — `0.2.1`

## Riwayat

| Versi | Tanggal | Catatan |
|---|---|---|
| 0.2.1 | 2026-12-07 | Perbaikan UI: parser SSE buang prefix `data:` di tiap baris |
| 0.2.0 | 2026-12-07 | System prompt bisa disesuaikan: file `system-prompt.md` (default prompt IntegrasiHub/DITJEN INTRAM) + override per-request |
| 0.1.0 | 2026-12-07 | Rilis pertama: webhook + chat + SSE + sesi file JSON + 2 MCP + UI contoh + autodeploy |
