#!/usr/bin/env bash
# Makes the key that proves an update is yours. Run it once, on your own
# computer. The secret half goes to GitHub and nowhere else; the other half
# goes in the repository, in system/updates.pub.
set -euo pipefail
cd "$(dirname "$0")/.."
[ -s system/updates.pub ] && { echo "There's a key already (system/updates.pub). A computer with KalibreOS on it only takes updates proved by that one."; exit 1; }
secret=$(mktemp); trap 'rm -f "$secret"' EXIT
openssl genpkey -algorithm ed25519 -out "$secret"
openssl pkey -in "$secret" -pubout -outform DER | tail -c 32 | base64 > system/updates.pub
cat <<T
1. On GitHub, open KalibreOS › Settings › Secrets and variables › Actions › New repository secret.
2. Name: KOS_SIGNING_KEY
3. Secret: everything between the lines, both ends included.

T
cat "$secret"
cat <<'T'

4. Keep a copy somewhere safe, such as a password manager. Without it, computers with
   KalibreOS on them can't be updated.
5. Commit system/updates.pub.
T
