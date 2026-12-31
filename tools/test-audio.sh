#!/usr/bin/env bash
# The sound service against a real PipeWire: is what it says true? Needs what
# test-sound.sh does, and the services built. tools/test-audio.sh [FOLDER with them]
set -u
where=$(cd "${1:-$(dirname "$0")/../services/target/debug}" && pwd) || exit 1
. "$(dirname "$0")/own-sound.sh"
export KOS_RUN=$T/run/kalibre KOS_DATA=$T/data
python3 - "$T/tone.wav" <<'P'
import math, struct, sys, wave
w = wave.open(sys.argv[1], "wb"); w.setnchannels(2); w.setsampwidth(2); w.setframerate(48000)
w.writeframes(b"".join(struct.pack("<hh", *[int(12000 * math.sin(i * .06))] * 2) for i in range(48000 * 60)))
P
# ask METHOD JSON [KEY…]: the answer, or that part of it, or what went wrong.
ask() { python3 - "$KOS_RUN/audio.sock" "$@" <<'P'
import json, socket, sys
s = socket.socket(socket.AF_UNIX); s.settimeout(20); s.connect(sys.argv[1])
s.sendall((json.dumps({"id": 1, "method": sys.argv[2], "params": json.loads(sys.argv[3])}) + "\n").encode())
r = json.loads(s.makefile().readline())
if "error" in r: print("wrong:", r["error"]["message"]); sys.exit()
v = r["result"]
for k in sys.argv[4:]: v = v[k] if v is not None else None
print(json.dumps(v))
P
}
# Until it says so, or fifteen seconds.
until_says() { local want=$1 got; shift; for _ in $(seq 30); do got=$(ask "$@"); [ "$got" = "$want" ] && break; sleep 0.5; done; echo "$got"; }
engine() { pw-metadata -n settings 0 | sed -n "s/.*key:'$1' value:'\([0-9]*\)'.*/\1/p"; }

start "$where/kos-audio"
for _ in $(seq 50); do [ -S "$KOS_RUN/audio.sock" ] && break; sleep 0.1; done
pw-play --target speakers "$T/tone.wav" > /dev/null 2>&1 & tone=$!; pids+=($tone)
expect "it sees what the engine is really running at" "$(until_says 48000 state '{}' now rate)" 48000
expect "a rate is set" "$(ask set_rate '{"rate": 96000}')" true
expect "the engine has it" "$(engine clock.force-rate)" 96000
expect "and is running at it" "$(until_says 96000 state '{}' now rate)" 96000
expect "a buffer is set" "$(ask set_buffer '{"size": 256}')" true
expect "and the engine is running with it" "$(until_says 256 state '{}' now buffer)" 256
sleep 5
expect "so there’s nothing to warn of" "$(ask state '{}' differs)" null
# As if the hardware had held on to its own.
pw-metadata -n settings 0 clock.force-rate 48000 > /dev/null
for _ in $(seq 30); do differs=$(ask state '{}' differs); [ "$differs" != null ] && break; sleep 0.5; done
expect "when it runs at another rate, it says so" "$(echo "$differs" | grep -c '48 kHz, not the 96 kHz')" 1
ask set_rate '{"rate": 96000}' > /dev/null
ask set_lock '{"on": true}' > /dev/null
expect "nothing changes under Recording Lock" "$(ask set_rate '{"rate": 48000}' | grep -c 'Recording Lock is on')$(engine clock.force-rate)" 196000
ask set_lock '{"on": false}' > /dev/null
# Two cables between the speakers and an input, one 20 ms longer than the
# other. What's measured has to differ by just that.
kill "$tone"; sleep 1
for c in 10 30; do pw-loopback -d 0.0$c -C speakers -i '{ stream.capture.sink=true }' -o "{ media.class=Audio/Source node.name=cable$c }" > "$T/cable$c.log" 2>&1 & pids+=($!); done
sleep 2
for c in 10 30; do
  port=$(pw-link -o | grep -m1 "^cable$c:")
  ask measure "{\"out\": \"speakers:playback_FL\", \"in\": \"$port\"}" samples > "$T/samples$c"; echo "      a cable of $c ms, from $port: $(cat "$T/samples$c") samples at 96 kHz"
done
expect "a delay is measured to the sample" "$(python3 -c "
a, b = (open(f'$T/samples{c}').read().strip() for c in (10, 30))
print('yes' if a.isdigit() and b.isdigit() and abs(int(b) - int(a) - 1920) <= 1 and 960 <= int(a) < 960 + 8 * 256 else a + ' and ' + b)")" yes
expect "with no cable, it says so" "$(ask measure '{"out": "speakers:playback_FL", "in": "mic:capture_FL"}' | grep -c 'Nothing came back')" 1
expect "and nothing it heard is left behind" "$(find "$T" -name 'measure-*' | wc -l | tr -d ' ')" 0
kill "${pids[1]}"; sleep 1   # own-sound.sh starts PipeWire second
expect "with no engine, a change isn’t said to have worked" "$(ask set_rate '{"rate": 44100}' | grep -c '^wrong:')" 1
expect "and what was set stays" "$(ask state '{}' rate)" 96000
[ $bad = 0 ] || tail -20 "$T/kos-audio.log"
exit $bad
