#!/usr/bin/env bash
# Every check there is, at once: tools/test.sh
# (nix develop -c tools/test.sh brings what it needs.)
set -u
cd "$(dirname "$0")/.."
T=$(mktemp -d)
(cd services && cargo test 2>&1 && cargo build 2>&1 && ../tools/test-ai.py) > "$T/services" 2>&1 & a=$!
tools/test-sound.sh > "$T/sound" 2>&1 & b=$!
(cmake -S ui -B "$T/ui-build" -G Ninja -DCMAKE_INSTALL_PREFIX="$T/ours" > /dev/null && cmake --build "$T/ui-build" > /dev/null && cmake --install "$T/ui-build" > /dev/null && ctest --test-dir "$T/ui-build" --output-on-failure) > "$T/ui" 2>&1 & c=$!
bad=0
wait $a || { bad=1; echo "SERVICES"; grep -vE "Compiling|^test .* ok$" "$T/services" | tail -40; }
wait $c || { bad=1; echo "WINDOWS"; tail -40 "$T/ui"; }
PATH="$T/ours/bin:$PATH" QT_PLUGIN_PATH="${QML2_IMPORT_PATH//qt-6\/qml/qt-6/plugins}" tools/test-desk.py > "$T/desk" 2>&1 & d=$!   # once kos-mcp and kos-ui are built: it clicks with one, and starts the bar with the other
wait $b || { bad=1; echo "SOUND"; cat "$T/sound"; }
[ -x services/target/debug/kos-audio ] && { tools/test-audio.sh > "$T/audio" 2>&1 || { bad=1; echo "THE SOUND SERVICE"; cat "$T/audio"; }; }
tools/test-asio.sh > "$T/asio" 2>&1 || { bad=1; echo "ASIO"; cat "$T/asio"; }
wait $d || { bad=1; echo "THE DESK"; cat "$T/desk"; }
grep -hE "^test result|tests passed" "$T"/{services,ui}; grep -c '^ok' "$T/sound" | sed 's/$/ of the sound walls hold/'
grep -c '^ok' "$T/audio" | sed 's/$/ of 14 for the sound service/'; grep 'a cable of' "$T/audio"
grep -c '^ok' "$T/desk" | sed 's/$/ of 7 for the desk/'
grep -c '^ok' "$T/asio" | sed 's/$/ of 3 for ASIO/'
[ $bad = 0 ] && echo "All good."
exit $bad
