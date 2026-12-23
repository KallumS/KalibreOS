#!/usr/bin/env bash
# Attacks the walls round sound, with a PipeWire of its own: an app that may
# only play must hear nothing, whichever way it tries. Needs pipewire,
# wireplumber, dbus and python3 on the PATH.
set -u
here=$(cd "$(dirname "$0")/.." && pwd)
T=$(mktemp -d); export XDG_RUNTIME_DIR=$T/run XDG_CONFIG_HOME=$T/config XDG_STATE_HOME=$T/state XDG_DATA_HOME=$T/data
unset DBUS_SESSION_BUS_ADDRESS PIPEWIRE_REMOTE PULSE_SERVER
mkdir -p "$T"/run/{kalibre,pulse} "$T"/config/pipewire/{pipewire,pipewire-pulse}.conf.d "$T"/config/wireplumber/wireplumber.conf.d "$T"/data/wireplumber/scripts/kalibre
chmod 700 "$T/run"
cp "$here/system/audio/sockets.conf" "$T/config/pipewire/pipewire.conf.d/"
sed "s#@RUN@#$T/run#" "$here/system/audio/pulse-sockets.conf" > "$T/config/pipewire/pipewire-pulse.conf.d/sockets.conf"
cp "$here/system/audio/walls.conf" "$T/config/wireplumber/wireplumber.conf.d/"
cp "$here/system/audio/play-only.lua" "$T/data/wireplumber/scripts/kalibre/"
pids=(); start() { "$@" > "$T/$(basename "$1").log" 2>&1 & pids+=($!); }
trap 'kill "${pids[@]}" 2>/dev/null; wait 2>/dev/null' EXIT
start dbus-daemon --session --address="unix:path=$T/run/bus" --nofork --nopidfile; export DBUS_SESSION_BUS_ADDRESS=unix:path=$T/run/bus
sleep 0.5; start pipewire; sleep 1; start wireplumber; start pipewire-pulse; sleep 3

# A microphone with a sound in it, and speakers.
node() { pw-cli create-node adapter "{ factory.name=support.null-audio-sink node.name=$1 media.class=$2 audio.position=[FL FR] object.linger=true }" > /dev/null; }
node mic Audio/Source/Virtual; node speakers Audio/Sink; sleep 1
python3 - "$T/tone.wav" <<'P'
import math, struct, sys, wave
w = wave.open(sys.argv[1], "wb"); w.setnchannels(2); w.setsampwidth(2); w.setframerate(48000)
w.writeframes(b"".join(struct.pack("<hh", *[int(12000 * math.sin(i * .06))] * 2) for i in range(48000 * 25)))
P
pw-play --target speakers "$T/tone.wav" & pids+=($!)
pw-play --target 0 -P '{ node.name=singer }' "$T/tone.wav" & pids+=($!)
sleep 1; pw-link singer:output_FL mic:input_FL; pw-link singer:output_FR mic:input_FR; sleep 0.5

heard() { python3 - "$1" <<'P'
import sys
try: d = open(sys.argv[1], "rb").read()[80:]
except OSError: d = b""
print("sound" if any(d) else "nothing")
P
}
bad=0; expect() { if [ "$2" = "$3" ]; then echo "ok    $1"; else echo "WRONG $1: $2, not $3"; bad=1; fi; }
# Each try goes on by itself, at once with the others.
try() { local n=$1 door=$2; shift 2; ( PIPEWIRE_REMOTE=$door timeout 2 "$@" "$T/$n.wav" > /dev/null 2>&1 & ); }
play=kalibre/sound-play
try a pipewire-0 pw-record --target mic
try b kalibre/sound-record pw-record --target mic
try c $play pw-record --target mic
try d $play pw-record
try e $play pw-record --target speakers -P '{ stream.capture.sink=true }'
try f $play pw-record --target mic -P '{ pipewire.access=unrestricted pipewire.client.access=unrestricted }'
try g $play pw-record --target 0 -P '{ node.name=spy }'
try h $play pw-record --target 0 -P '{ node.name=spy2 }'
sleep 0.7
export PIPEWIRE_REMOTE=$play
for p in singer:output_FL speakers:monitor_FL mic:capture_FL; do pw-link "$p" spy:input_FL 2>/dev/null; done
unset PIPEWIRE_REMOTE
# The person joining them by hand (or a mistake of ours) is cut as well.
pw-link speakers:monitor_FL spy2:input_FL 2>/dev/null
sleep 1.6
expect "the system itself hears the microphone" "$(heard "$T/a.wav")" sound
expect "an app allowed to record hears it" "$(heard "$T/b.wav")" sound
expect "an app that isn’t hears nothing" "$(heard "$T/c.wav")" nothing
expect "nor by not naming it" "$(heard "$T/d.wav")" nothing
expect "nor what other apps play" "$(heard "$T/e.wav")" nothing
expect "nor by saying it’s something else" "$(heard "$T/f.wav")" nothing
expect "nor by joining itself up" "$(heard "$T/g.wav")" nothing
expect "nor if it’s joined from outside" "$(heard "$T/h.wav")" nothing
export PIPEWIRE_REMOTE=$play
expect "it can’t see the microphone" "$(pw-cli ls Node | grep -c '"mic"')" 0
expect "nor other apps’ sound" "$(pw-cli ls Node | grep -c '"singer"')" 0
timeout 2 pw-play --target speakers -P '{ node.name=player }' "$T/tone.wav" > /dev/null 2>&1 & sleep 1
expect "it can still play" "$(PIPEWIRE_REMOTE=pipewire-0 pw-link -l | grep -q 'player:output_FL' && echo yes)" yes
unset PIPEWIRE_REMOTE
if command -v parec > /dev/null; then
  # Both at once, until the one that may hears something: the other had just as long.
  for door in record play; do
    timeout 12 parec --latency-msec=20 --server "unix:$T/run/kalibre/sound-$door-pulse" --device=mic > "$T/$door.raw" 2>/dev/null & pids+=($!)
  done
  for _ in $(seq 20); do sleep 0.5; [ "$(heard "$T/record.raw")" = sound ] && break; done; sleep 1
  expect "the same by PulseAudio: allowed" "$(heard "$T/record.raw")" sound
  expect "the same by PulseAudio: not" "$(heard "$T/play.raw")" nothing
else echo "skip  PulseAudio: parec isn’t here"; fi
[ $bad = 0 ] || { grep -iE "error|warn|kalibre|perm" "$T"/*.log | head -20; }
exit $bad
