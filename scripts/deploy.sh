#!/usr/bin/env bash
# Deploy di VPS "uy": pull -> build image -> recreate container -> cek /health.
# Dipakai oleh GitHub Actions (.github/workflows/deploy.yml) dan bisa
# dijalankan manual di VPS. TIDAK menyentuh file .env.
set -euo pipefail
cd "$(dirname "$0")/.."

if [ ! -f .env ]; then
  echo "ERROR: file .env belum ada. Salin .env.example ke .env lalu isi key-nya." >&2
  exit 1
fi

git pull --ff-only origin main
# Folder data harus bisa ditulis user `nobody` (uid 65534) di dalam container.
mkdir -p data
sudo chown -R 65534:65534 data
sudo nerdctl build -t nusantara-webhook-chat:latest .
sudo nerdctl rm -f nusantara-webhook-chat || true
sudo nerdctl run -d --name nusantara-webhook-chat --restart unless-stopped \
  --env-file .env \
  -p 127.0.0.1:8097:8080 \
  -v "$PWD/data:/app/data" \
  -v "$PWD/system-prompt.md:/app/system-prompt.md:ro" \
  nusantara-webhook-chat:latest

sleep 3
curl -fsS http://127.0.0.1:8097/health
echo
echo "OK: nusantara-webhook-chat jalan di http://127.0.0.1:8097"
