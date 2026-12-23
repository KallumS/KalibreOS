#!/usr/bin/env bash
# Makes what goes on a release: the image to write to a stick, and the update
# for computers that have KalibreOS. tools/release.sh SYSTEM IMAGE OUT BUILD [NOTES]
# With KOS_SIGNING_KEY set, the update is signed; without it there's no update.
set -euo pipefail
system=$(readlink -f "$1") image=$2 out=$3 build=$4 notes=${5:-}
mkdir -p "$out"
# GitHub takes files up to 2 GB.
size=$((1900 * 1024 * 1024))

if [ -n "$image" ]; then
  zstd -T0 -12 --long=27 -q -c "$image" | split -b $size -d -a 1 - "$out/KalibreOS-$build.img.zst."
  # One piece is just the image.
  [ -e "$out/KalibreOS-$build.img.zst.1" ] || mv "$out/KalibreOS-$build.img.zst.0" "$out/KalibreOS-$build.img.zst"
fi
[ -n "${KOS_SIGNING_KEY:-}" ] || { echo "No KOS_SIGNING_KEY: the image only, with no update."; exit 0; }

# What NixOS signed comes from NixOS. The rest is ours, and travels with the update.
nix path-info --recursive --sigs --json --json-format 1 "$system" > "$out/paths.json"
jq -r 'to_entries[] | select(any(.value.signatures[]?; startswith("cache.nixos.org-1:"))) | .key' "$out/paths.json" > "$out/shared.txt"
nix-store --query --requisites "$system" | grep -vxFf "$out/shared.txt" > "$out/ours.txt"
xargs nix-store --export < "$out/ours.txt" | zstd -T0 -12 -q | split -b $size -d -a 1 - "$out/update-$build.zst."
echo "$(wc -l < "$out/ours.txt") paths travel with the update; $(wc -l < "$out/shared.txt") come from NixOS."
rm "$out/paths.json" "$out/ours.txt"

part() { jq -n --arg n "$(basename "$1")" --arg h "$(sha256sum "$1" | cut -d' ' -f1)" '{name: $n, sha256: $h}'; }
for f in "$out/update-$build.zst."*; do part "$f"; done | jq -s \
  --argjson build "$build" --arg system "$system" --arg notes "$notes" --argjson shared "$(part "$out/shared.txt")" \
  '{build: $build, system: $system, parts: ., shared: $shared, notes: $notes}' > "$out/release.json"
key=$(mktemp); trap 'rm -f "$key"' EXIT; printf '%s\n' "$KOS_SIGNING_KEY" > "$key"
openssl pkeyutl -sign -rawin -inkey "$key" -in "$out/release.json" | base64 -w0 > "$out/release.json.sig"
