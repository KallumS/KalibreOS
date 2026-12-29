# A PipeWire of its own, with KalibreOS's walls, a microphone and speakers that
# aren't there. Sourced by test-sound.sh, test-asio.sh and test-audio.sh. Leaves its folder in T.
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
node() { pw-cli create-node adapter "{ factory.name=support.null-audio-sink node.name=$1 media.class=$2 audio.position=[FL FR] node.physical=true node.terminal=true object.linger=true }" > /dev/null; }
node mic Audio/Source/Virtual; node speakers Audio/Sink; sleep 1

heard() { python3 - "$1" <<'P'
import sys
try: d = open(sys.argv[1], "rb").read()[80:]
except OSError: d = b""
print("sound" if any(d) else "nothing")
P
}
bad=0; expect() { if [ "$2" = "$3" ]; then echo "ok    $1"; else echo "WRONG $1: $2, not $3"; bad=1; fi; }
