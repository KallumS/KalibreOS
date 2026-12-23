#!/usr/bin/env bash
# Plays through ASIO from a Windows app, set up as KalibreOS sets one up
# (kos-wine) and let in by the door apps get. Needs what test-sound.sh does,
# and wine, KOS_WINEASIO, KOS_JACK and KOS_ASIO_TEST, which `nix develop` brings;
# and to be let lock memory, as system/sound.nix lets the person's programs.
set -u
[ "$(id -u)" = 0 ] || [ "$(ulimit -l)" = unlimited ] || echo "note: locked memory is limited here (ulimit -l), so WineASIO will likely fail"
. "$(dirname "$0")/own-sound.sh"
export HOME=$T/home WINEDEBUG=-all; mkdir -p "$HOME"; unset DISPLAY WAYLAND_DISPLAY
pw-metadata -n settings 0 clock.force-quantum 64 > /dev/null
timeout 300 env LD_LIBRARY_PATH="$KOS_JACK" PIPEWIRE_REMOTE=kalibre/sound-play bash "$here/system/apps/kos-wine" "$KOS_ASIO_TEST" > "$T/said" 2> "$T/wine.log" & app=$!
# Until it's playing, then what comes out of the speakers.
for _ in $(seq 300); do grep -q "samples at" "$T/said" && break; kill -0 $app 2>/dev/null || break; sleep 1; done
timeout 2 pw-record --target speakers -P '{ stream.capture.sink=true }' "$T/out.wav" > /dev/null 2>&1
wait $app; tr -d '\r' < "$T/said" > "$T/says"
expect "a Windows app finds ASIO, at the engine’s own delay" "$(grep -oE '[0-9]+ samples at [0-9]+' "$T/says")" "64 samples at 48000"
expect "it plays" "$(grep -xE 'playing|silent' "$T/says")" playing
expect "and it’s heard" "$(heard "$T/out.wav")" sound
[ $bad = 0 ] || { cat "$T/says"; tail -20 "$T/wine.log"; }
exit $bad
