#!/usr/bin/env bash
# Baixa os módulos oficiais assinados do PawnIO.Modules para
# src-tauri/pawnio-modules/, onde o build.rs os embute no binário.
# Versão e hashes fixos: qualquer diferença aborta o script.
# Usado pelo workflow de release; também serve para desenvolver localmente.
set -euo pipefail

VERSION="0.2.12"
URL="https://github.com/namazso/PawnIO.Modules/releases/download/${VERSION}/release_${VERSION//./_}.zip"
ZIP_SHA256="09698897ce19b92f1043a2e322cfcf0b1fe823e0b576971b178a65244fb0af9d"

# Os quatro módulos que o Inspectre carrega, com o SHA-256 de cada um.
MODULES=(
  "IntelMSR.bin 30a5a302283de1e080dfee99e686eca91d7e53e911095cb91a320fb961f1ce12"
  "AMDFamily17.bin dae74615761b78bdf064dfb3e136252ddcc6fc727d88f14738d0e5800d427a91"
  "SmbusI801.bin a0f7d066e7efda28c0e754c1f52dbd8dc280d388ba8575b514a80cb67490530c"
  "SmbusPIIX4.bin 91f9b4b1c39e3d399ce48477a89d8f6bd3e58a2241064a4daec3a1513dff56e5"
)

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
dest="${root}/src-tauri/pawnio-modules"
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT

check() {
  local file="$1" expected="$2" actual
  actual="$(sha256sum "$file" | cut -d' ' -f1)"
  if [ "$actual" != "$expected" ]; then
    echo "SHA-256 divergente em $(basename "$file"): esperado $expected, obtido $actual" >&2
    exit 1
  fi
}

curl --fail --silent --show-error --location --output "${work}/modules.zip" "$URL"
check "${work}/modules.zip" "$ZIP_SHA256"
unzip -q "${work}/modules.zip" -d "${work}/x"

for entry in "${MODULES[@]}"; do
  read -r name sha <<<"$entry"
  check "${work}/x/${name}" "$sha"
done

mkdir -p "$dest"
for entry in "${MODULES[@]}"; do
  read -r name _ <<<"$entry"
  cp "${work}/x/${name}" "${dest}/${name}"
done
echo "PawnIO.Modules ${VERSION}: ${#MODULES[@]} módulos em ${dest}"
