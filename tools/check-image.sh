#!/usr/bin/env bash
# Is every piece in an image what the system says it is? Installing copies
# each by its fingerprint, and stops at the first that's wrong.
# tools/check-image.sh IMAGE   (as root: it opens the image, read-only)
set -euo pipefail
at=$(mktemp -d)
trap 'umount "$at" 2>/dev/null || true; rmdir "$at"' EXIT
start=$(partx --show --noheadings --output START --nr 2 "$1" | tr -d ' ')
mount -t btrfs -o "ro,loop,offset=$((start * 512))" "$1" "$at"
export at
list=$(awk '/^sha256:/ { print was, $0 } { was = $0 }' "$at/nix-path-registration")
wrong=$(echo "$list" \
  | xargs -P "$(nproc)" -L 1 sh -c '[ "sha256:$(nix-hash --type sha256 --base32 "$at$0")" = "$1" ] || echo "$0"')
[ -z "$wrong" ] || { echo "Not what they should be:"; head -20 <<< "$wrong"; exit 1; }
echo "All $(wc -l <<< "$list") pieces are what they should be."
