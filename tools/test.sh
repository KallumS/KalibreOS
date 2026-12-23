#!/usr/bin/env bash
# Every check there is, at once: tools/test.sh
# (nix develop -c tools/test.sh brings what it needs.)
set -u
cd "$(dirname "$0")/.."
T=$(mktemp -d)
(cd services && cargo test 2>&1 && cargo build 2>&1 && ../tools/test-ai.py) > "$T/services" 2>&1 & a=$!
tools/test-sound.sh > "$T/sound" 2>&1 & b=$!
(cmake -S ui -B "$T/ui-build" -G Ninja > /dev/null && cmake --build "$T/ui-build" > /dev/null && ctest --test-dir "$T/ui-build" --output-on-failure) > "$T/ui" 2>&1 & c=$!
bad=0
wait $a || { bad=1; echo "SERVICES"; grep -vE "Compiling|^test .* ok$" "$T/services" | tail -40; }
tools/test-desk.py > "$T/desk" 2>&1 & d=$!   # once kos-mcp is built: it clicks with it
wait $b || { bad=1; echo "SOUND"; cat "$T/sound"; }
tools/test-asio.sh > "$T/asio" 2>&1 || { bad=1; echo "ASIO"; cat "$T/asio"; }
wait $d || { bad=1; echo "THE DESK"; cat "$T/desk"; }
wait $c || { bad=1; echo "WINDOWS"; tail -40 "$T/ui"; }
grep -hE "^test result|tests passed" "$T"/*; grep -c '^ok' "$T/sound" | sed 's/$/ of the sound walls hold/'
grep -c '^ok' "$T/desk" | sed 's/$/ of 5 for the desk/'
grep -c '^ok' "$T/asio" | sed 's/$/ of 3 for ASIO/'
[ $bad = 0 ] && echo "All good."
exit $bad
