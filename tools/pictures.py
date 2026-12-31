#!/usr/bin/env python3
"""Draws the guide's pictures again, from the windows as they are now.

    nix develop -c tools/pictures.py              all of them, into docs/pictures
    nix develop -c tools/pictures.py sound apps   only those

The windows and the services are the real ones, on a made-up musician's Home
(demo_home.py). Two services are stood in for, as they'd need a computer of
their own: the sound devices (kos-audio) and the machine (kos-system). What
they say is below, shaped as the real ones say it.

Not drawn here, but photographed in a virtual computer (try.py) or on a desk
with no screen: start-up.png, lock.png, windows-app.png, kalibre.png, plug-in.png.
"""
import concurrent.futures, json, os, socket, subprocess, sys, tempfile, threading, time
from pathlib import Path

repo = Path(__file__).resolve().parent.parent
OUT = repo / "docs/pictures"

# ---- What the stand-ins say ----
def port(node, name, title, midi=False): return {"port": f"{node}:{name}", "title": title, "midi": midi}
def node(id, name, title, kind, outs=(), ins=(), default=False, volume=0.8, running=True):
    return {"id": id, "name": name, "title": title, "kind": kind, "running": running, "volume": volume, "mute": False, "bus": None, "default": default,
            "outputs": [port(name, *p) for p in outs], "inputs": [port(name, *p) for p in ins]}
SOUND = {
    "nodes": [
        node(40, "interface-out", "Studio Interface", "output", ins=[("playback_1", "playback_1"), ("playback_2", "playback_2"), ("playback_3", "playback_3"), ("playback_4", "playback_4")], default=True),
        node(41, "laptop-out", "Built-in Speakers", "output", ins=[("playback_FL", "playback_FL"), ("playback_FR", "playback_FR")], volume=0.5, running=False),
        node(42, "interface-in", "Studio Interface", "input", outs=[("capture_1", "capture_1"), ("capture_2", "capture_2")], default=True, volume=1),
        node(43, "keyboard", "Stage Keyboard", "midi", outs=[("out", "Keys", True)], ins=[("in", "Keys", True)]),
        node(50, "Kalibre", "Kalibre", "app", outs=[("out_1", "output_1"), ("out_2", "output_2"), ("midi_out", "MIDI out", True)], ins=[("in_1", "input_1"), ("in_2", "input_2"), ("midi_in", "MIDI in", True)]),
        node(51, "Browser", "Browser", "playing", outs=[("output_FL", "output_FL"), ("output_FR", "output_FR")], volume=0.65),
    ],
    "links": [["Browser:output_FL", "Kalibre:in_1"], ["Browser:output_FR", "Kalibre:in_2"], ["Kalibre:out_1", "interface-out:playback_1"], ["Kalibre:out_2", "interface-out:playback_2"],
              ["interface-in:capture_1", "Kalibre:in_1"], ["keyboard:out", "Kalibre:midi_in"]],
    "buffer": 64, "buffer_ms": 1.33, "auto": True, "sizes": [16, 32, 64, 128, 256, 512, 1024], "rate": 48000, "late": 0, "load": 0.12, "routes": [], "locked": False, "differs": None, "measuring": False, "measured": {"ms": 6.6, "samples": 317, "buffer": 64, "rate": 48000, "device": "Studio Interface"}, "now": {"device": "Studio Interface", "buffer": 64, "rate": 48000, "own_rate": 48000},
}
SYSTEM = {
    "about": {"build": 27, "portable": True, "undone": None, "chip": True, "kernel": "6.18.70-rt", "busy": None, "updates": ""},
    "networks": {"wired": False, "wifi": True, "found": [
        {"name": "Harbour Studio", "strength": 88, "on": True, "locked": True}, {"name": "Tidewater Guest", "strength": 61, "on": False, "locked": True}, {"name": "Quay Café", "strength": 30, "on": False, "locked": False}]},
    "bluetooth": {"there": True, "found": [{"address": "00:00:00:00:00:01", "name": "Headphones", "paired": True, "on": True}, {"address": "00:00:00:00:00:02", "name": "Page-turner Pedal", "paired": False, "on": False}]},
    "zones": {"now": "Europe/London", "all": ["Europe/London", "Europe/Paris"]},
    "drives": [{"id": "one", "path": "/dev/one", "serial": "FD1000-48213", "in_use": False, "name": "Fast Drive 1000", "size": 1_000_204_886_016, "removable": False, "bus": "nvme", "holds": ["Windows"]},
               {"id": "two", "path": "/dev/two", "serial": "PS5-0077", "in_use": True, "name": "Pocket SSD", "size": 500_107_862_016, "removable": True, "bus": "usb", "holds": []}],
}

def stand_in(path, says):
    s = socket.socket(socket.AF_UNIX); s.bind(str(path)); s.listen(50)
    def one(c):
        for line in c.makefile():
            m = json.loads(line)
            c.sendall((json.dumps({"id": m["id"], "result": says(m["method"])}) + "\n").encode())
    def all_():
        while True: threading.Thread(target=one, args=(s.accept()[0],), daemon=True).start()
    threading.Thread(target=all_, daemon=True).start()

# ---- The pictures: name, window, size, what it shows, then a crop (x, y, wide, high) and the theme ----
def pictures(home):
    m, kit, song, docs = f"{home}/Music", f"{home}/Music/Samples/Tape Kit", f"{home}/Music/Harbour Lights", f"{home}/Documents"
    mic = {"id": 1, "app": "org.kalibre.Kalibre", "name": "Kalibre", "permission": "microphone", "reason": "To record what you play and sing."}
    ai = {"id": 2, "app": "ai", "name": "Claude", "permission": "control:connect_sound", "reason": "connect sound", "detail": "Browser:output_FL, Kalibre:in_1", "once_only": True}
    ask = (362, 0, 552, 150)
    view = lambda folder, file: {"at": folder, "open": [f"{folder}/{file}"]}
    page = lambda p: {"page": p}
    return [
        ("desk", "bar", (1200, 800), {"open": "sound", "question": mic}),
        ("bar", "bar", (448, 560), {}, (0, 0, 76, 560)),
        ("panel-kalibreos", "bar", (448, 420), {"open": "system"}),
        ("panel-sound", "bar", (448, 640), {"open": "sound"}),
        ("panel-ai", "bar", (448, 640), {"open": "ai"}),
        ("panel-apps", "bar", (448, 640), {"open": "apps"}),
        ("question-app", "bar", (1200, 800), {"question": mic}, ask),
        ("question-ai", "bar", (1200, 800), {"question": ai}, ask),
        ("explorer", "explorer", (1200, 800), view(kit, "brk_04.wav")),
        ("view-picture", "explorer", (1100, 620), view(song, "Cover.png")),
        ("view-film", "explorer", (1100, 700), view(f"{home}/Videos", "Teaser.mp4")),
        ("view-pdf", "explorer", (1100, 740), view(docs, "Scan 0042.pdf")),
        ("view-midi", "explorer", (1100, 560), view(song, "Bass line.mid")),
        ("view-song", "explorer", (1100, 700), view(song, "Harbour Lights.kalibre")),
        ("kinds", "explorer", (1100, 560), {"way": "kinds", "at": "Drum Loop"}),
        ("connections", "explorer", (1200, 700), {"way": "connections", "how": "project"}),
        ("connections-people", "explorer", (1100, 500), {"way": "connections", "how": "person"}),
        ("search", "explorer", (1100, 500), {"way": "search", "search": "drum loop 96"}),
        ("sound", "settings", (1180, 1240), page("Sound")),
        ("patchbay", "settings", (1200, 800), page("Connections")),
        ("network", "settings", (1180, 520), page("Network")),
        ("bluetooth", "settings", (1180, 520), page("Bluetooth")),
        ("apps", "settings", (1180, 820), page("Apps")),
        ("permissions", "settings", (1200, 800), page("Permissions")),
        ("ai-control", "settings", (1180, 640), page("AI Control")),
        ("files", "settings", (1180, 520), page("Files")),
        ("appearance", "settings", (1200, 800), page("Appearance")),
        ("theme-creator", "settings", (1200, 800), {"page": "Appearance", "making": True}, None, 10),
        ("silver-lagoon", "explorer", (1100, 560), {"way": "kinds", "at": "Drum Loop"}, None, 4),
        ("keyboard", "settings", (1180, 620), page("Keyboard and Time")),
        ("updates", "settings", (1180, 560), page("Updates")),
        ("activity", "settings", (1180, 610), page("Activity")),
        ("install", "settings", (1180, 700), page("Install")),
        ("install-sure", "settings", (1180, 860), {"page": "Install", "sure": True}),
    ]

def main(wanted):
    if not os.environ.get("KOS_ASIO_TEST"): sys.exit("Run it as: nix develop -c tools/pictures.py")
    made = lambda what: subprocess.check_output(["nix", "build", f"{repo}#{what}", "--no-link", "--print-out-paths"], text=True).strip() + "/bin"
    ui, services = made("ui"), made("services")
    # Short, as it's in the pictures' addresses; and a Unix socket's name can't be long.
    with tempfile.TemporaryDirectory(prefix="kos") as t:
        t = Path(t); home, run, data = t / "home", t / "run", t / "data"
        for d in (home, run, data): d.mkdir()
        subprocess.run([sys.executable, repo / "tools/demo_home.py", home], check=True)
        # Work done over a week or two, not all at once.
        for i, f in enumerate(sorted(home.rglob("*.*"))): os.utime(f, (when := 1797670800 - 86400 * (i * 5 % 13) - 600 * i, when))
        env = dict(os.environ, HOME=str(home), KOS_RUN=str(run), XDG_RUNTIME_DIR=str(run), KOS_DATA=str(data), XDG_CACHE_HOME=str(t / "cache"), KOS_APPS=str(repo / "apps"),
                   KOS_LOG=str(data / "activity.jsonl"), KOS_QML=str(repo / "ui/qml"), QT_SCALE_FACTOR="2", QT_LOGGING_RULES="*.info=false", LC_ALL="C.UTF-8")
        env.pop("QT_QPA_PLATFORM", None)
        stand_in(run / "audio.sock", lambda what: SOUND if what == "state" else True)
        stand_in(run / "system.sock", lambda what: SYSTEM.get(what, True))
        going = []
        try:
            for s in ("log", "permit", "apps", "index", "mcp"):
                going.append(subprocess.Popen([f"{services}/kos-{s}"], env=env, stdout=subprocess.DEVNULL, stderr=open(t / f"{s}.err", "w")))
                for _ in range(100):
                    if (run / f"{s}.sock").exists(): break
                    time.sleep(0.05)
            def ask(service, method, **p):
                c = socket.socket(socket.AF_UNIX); c.settimeout(60); c.connect(str(run / f"{service}.sock"))
                c.sendall((json.dumps({"id": 1, "method": method, "params": p}) + "\n").encode())
                r = json.loads(c.makefile().readline())
                if "error" in r: sys.exit(f"{service} {method}: {r['error']}")
                return r["result"]
            # A few days of use, written down by the services themselves where they can.
            say = lambda what, **d: ask("log", "append", what=what, detail=d)
            say("system.updated", build=27, **{"from": 26})
            (home / "Downloads/Tape Machine.exe").write_bytes(b"MZ")
            ask("apps", "add", what=str(home / "Downloads/Tape Machine.exe"))
            ask("apps", "add", what="https://chords.example", name="Chord Book")
            for app, permission, answer in [("org.kalibre.Kalibre", "files:Music", "allow"), ("org.kalibre.Kalibre", "microphone", "allow"), ("org.kalibre.Browser", "network", "allow"), ("org.kalibre.Browser", "camera", "deny")]:
                ask("permit", "set", app=app, permission=permission, answer=answer)
            say("app.opened", app="org.kalibre.Kalibre", name="Kalibre", files=["Harbour Lights.kalibre"])
            say("sound.connected", **{"from": "Browser:output_FL", "to": "Kalibre:in_1"})
            ask("mcp", "set", on=True)
            for m in ({"method": "initialize", "params": {"clientInfo": {"name": "Claude"}}}, {"method": "tools/call", "params": {"name": "get_system", "arguments": {}}},
                      {"method": "tools/call", "params": {"name": "search_files", "arguments": {"words": "drum loop 96"}}}):
                ask("mcp", "message", message=json.dumps({"jsonrpc": "2.0", "id": 1, **m}))
            ask("index", "scan")

            def draw(name, window, size, show, crop=None, theme=0):
                mine = dict(env)
                if theme:
                    look = t / f"look{theme}"; look.mkdir(exist_ok=True)
                    (look / "look.json").write_text(json.dumps({"theme": theme, "size": 100, "fades": True})); mine["KOS_DATA"] = str(look)
                out = OUT / f"{name}.png"
                # Held to 8 GB: a window that runs away is stopped, not the computer.
                r = subprocess.run(["bash", "-c", 'ulimit -v 8000000; exec timeout 60 "$@"', "-", f"{ui}/kos-ui", "render", window, str(out), "%dx%d" % size, json.dumps(show)], env=mine, capture_output=True, text=True)
                if r.returncode: return f"WRONG {name}: {r.stderr.strip()[-300:]}"
                cut = ["-crop", "%dx%d+%d+%d" % (crop[2] * 2, crop[3] * 2, crop[0] * 2, crop[1] * 2), "+repage"] if crop else []
                subprocess.run(["magick", out, *cut, "-strip", "-define", "png:compression-level=9", out], check=True)
                return f"ok    {name}"
            OUT.mkdir(exist_ok=True)
            todo = [p for p in pictures(home) if not wanted or p[0] in wanted]
            if missing := set(wanted) - {p[0] for p in todo}: sys.exit(f"There's no picture called {', '.join(missing)}.")
            with concurrent.futures.ThreadPoolExecutor(3) as pool: said = list(pool.map(lambda p: draw(*p), todo))
            print("\n".join(said))
            return any(s.startswith("WRONG") for s in said)
        finally:
            for p in going: p.terminate()
            for p in going: p.wait()

if __name__ == "__main__": sys.exit(main(sys.argv[1:]))
