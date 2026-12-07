#!/usr/bin/env bash
# Membuat deploy key khusus GitHub Actions -> VPS ini.
# JALANKAN SEKALI di VPS (bukan di laptop):  bash scripts/setup-deploy-key.sh
# Script ini:
#   1. Membuat keypair ed25519 ~/.ssh/nusantara-webhook-deploy (kalau belum ada).
#   2. Menambahkan public key ke ~/.ssh/authorized_keys VPS ini.
#   3. Menampilkan private key SEKALI — tempel ke GitHub repo
#      Settings -> Secrets and variables -> Actions sebagai `VPS_SSH_KEY`,
#      plus `VPS_HOST` dan `VPS_USER`. Jangan bagikan private key ke siapa pun.
set -euo pipefail

KEY="$HOME/.ssh/nusantara-webhook-deploy"
mkdir -p "$HOME/.ssh"
chmod 700 "$HOME/.ssh"

if [ ! -f "$KEY" ]; then
  ssh-keygen -t ed25519 -f "$KEY" -N "" -C "github-actions-nusantara-webhook-chat"
fi
grep -qxF "$(cat "$KEY.pub")" "$HOME/.ssh/authorized_keys" 2>/dev/null \
  || cat "$KEY.pub" >> "$HOME/.ssh/authorized_keys"
chmod 600 "$HOME/.ssh/authorized_keys"

echo
echo "== Tambahkan 3 secret ini di GitHub (repo Settings -> Secrets -> Actions) =="
echo "VPS_HOST=43.159.43.206"
echo "VPS_USER=ubuntu"
echo "VPS_SSH_KEY= (isi file di bawah ini, JANGAN dibagikan ke siapa pun)"
echo "----------------------------------------------------------------"
cat "$KEY"
echo "----------------------------------------------------------------"
