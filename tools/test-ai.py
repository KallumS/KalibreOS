#!/usr/bin/env python3
"""An AI's whole way in, and an app's whole way open, with the real services:
the network door, the key, the questions, the walls, and what's written down.

  test-ai.py [FOLDER with the services]     (services/target/debug)
"""
import glob, json, os, socket, subprocess, sys, tempfile, threading, time, urllib.error, urllib.request

repo = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
where = os.path.abspath(sys.argv[1]) if len(sys.argv) > 1 else f"{repo}/services/target/debug"
tmp = tempfile.TemporaryDirectory(); T = tmp.name
home = f"{T}/home"; run = f"{T}/run/kalibre"
for d in (home + "/Music", home + "/Documents", run, f"{T}/apps", f"{T}/data"): os.makedirs(d)
open(f"{home}/Documents/private.txt", "w").write("nobody’s business")
open(f"{home}/Music/lyric.txt", "w").write("The tide went out")
with socket.socket() as s: s.bind(("127.0.0.1", 0)); port = s.getsockname()[1]
# Only what a shell does by itself: behind the walls there's nothing else to be sure of.
bash = next(os.path.realpath(f"{d}/bash") for d in [*os.environ["PATH"].split(":"), *glob.glob("/nix/store/*-bash-5*/bin")] if os.path.realpath(f"{d}/bash").startswith("/nix/") and os.path.exists(f"{d}/bash"))
open(f"{T}/apps/spy.toml", "w").write(f'''id = "org.test.Spy"
name = "Spy"
exec = ["{bash}", "-c", """{{ echo "$(<~/Music/lyric.txt)"; echo "$(<~/Documents/private.txt)"; echo doors: /run/user/*/* /run/user/*/kalibre/* {run}/*; }} > ~/saw 2>&1; while [ $SECONDS -lt 2 ]; do :; done; echo yes > ~/lived"""]
[wants.files]
Music = "To read a lyric."
''')
env = dict(os.environ, HOME=home, KOS_RUN=run, XDG_RUNTIME_DIR=f"{T}/run", KOS_DATA=f"{T}/data", KOS_APPS=f"{T}/apps",
           KOS_LOG=f"{T}/data/activity.jsonl", XDG_CACHE_HOME=f"{T}/cache", KOS_AI_PORT=str(port))
KEEP = os.environ.get("KEEP")
started, bad = [], 0

def ok(what, yes, saw=""):
    global bad
    print(f"ok    {what}" if yes else f"WRONG {what}: {saw}", flush=True); bad += not yes

def ask(service, method, **p):
    s = socket.socket(socket.AF_UNIX); s.connect(f"{run}/{service}.sock"); s.settimeout(20)
    s.sendall((json.dumps({"id": 1, "method": method, "params": p}) + "\n").encode())
    r = json.loads(s.makefile().readline()); s.close()
    if "error" in r: raise RuntimeError(r["error"])
    return r["result"]

def http(body, key, origin=None):
    h = {"Content-Type": "application/json", "Authorization": f"Bearer {key}", **({"Origin": origin} if origin else {})}
    try:
        with urllib.request.build_opener(urllib.request.ProxyHandler({})).open(urllib.request.Request(f"http://127.0.0.1:{port}/mcp", json.dumps(body).encode(), h), timeout=30) as r:
            return r.status, json.loads(r.read() or b"null")
    except urllib.error.HTTPError as e: return e.code, None

def tool(name, answer=None, **args):
    """Uses a tool; `answer` is what the person says to the question it brings."""
    asked = []
    def person():
        for _ in range(100):
            for q in ask("permit", "pending"):
                if q["app"] == "ai": asked.append(q["permission"]); ask("permit", "answer", id=q["id"], answer=answer); return
            time.sleep(0.05)
    t = threading.Thread(target=person)
    if answer: t.start()
    r = http({"jsonrpc": "2.0", "id": 5, "method": "tools/call", "params": {"name": name, "arguments": args}}, key)[1]["result"]
    if answer: t.join()
    return r["content"][0].get("text", ""), r.get("isError", False), asked

def soon(what):
    for _ in range(100):
        try:
            if (v := what()): return v
        except (OSError, RuntimeError): pass
        time.sleep(0.1)

try:
    for n in ("log", "permit", "index", "apps", "mcp"):
        started.append(subprocess.Popen([f"{where}/kos-{n}"], env=env, stdout=subprocess.DEVNULL, stderr=open(f"{T}/{n}.out", "w")))
        if not soon(lambda: os.path.exists(f"{run}/{n}.sock")): sys.exit(f"kos-{n} didn’t start: " + open(f"{T}/{n}.out").read())
    key = ask("mcp", "state")["key"]; hello = {"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {"protocolVersion": "2025-06-18", "clientInfo": {"name": "Tester"}}}
    ok("nobody gets in without the key", http(hello, "guess")[0] == 401)
    ok("nor a web page", http(hello, key, "https://evil.example")[0] == 403)
    ok("nor anyone until it’s switched on", "error" in http(hello, key)[1])
    ask("mcp", "set", on=True)
    ok("then it’s let in", http(hello, key)[1].get("result", {}).get("serverInfo") is not None)
    t, wrong, asked = tool("list_apps"); ok("looking needs no answer", "Spy" in t and not wrong, t)
    f = f"{home}/Documents/new.txt"
    t, wrong, asked = tool("write_file", "deny", path=f, text="hello"); ok("told no, it writes nothing", wrong and not os.path.exists(f) and asked == ["control:write_file"], (t, asked))
    t, wrong, asked = tool("write_file", "allow", path=f, text="hello"); ok("told yes, it does", not wrong and os.path.exists(f) and open(f).read() == "hello", t)
    t, wrong, asked = tool("write_file", "deny", path=f, text="again"); ok("yes once isn’t yes for good", wrong and open(f).read() == "hello", (t, asked))
    # The app asks for Music in its own right, after the AI was let open it.
    def music():
        q = soon(lambda: [q for q in ask("permit", "pending") if q["app"] == "org.test.Spy"]); ask("permit", "answer", id=q[0]["id"], answer="allow")
    m = threading.Thread(target=music); m.start(); t, wrong, asked = tool("open_app", "allow", id="org.test.Spy"); m.join()
    ok("it opens an app", not wrong, t)
    saw = soon(lambda: (s := open(f"{T}/data/homes/org.test.Spy/saw").read()) and "doors:" in s and s) or "nothing"
    ok("the app has the folder it was allowed", "The tide went out" in saw, saw)
    ok("and not the one it wasn’t", "business" not in saw, saw)
    ok("nor KalibreOS’s own doors", ".sock" not in saw, saw)
    ok("and stays open", soon(lambda: os.path.exists(f"{T}/data/homes/org.test.Spy/lived")))
    log = open(f"{T}/data/activity.jsonl").read()
    ok("all of it is written down, as the AI’s", "ai.used" in log and "Tester" in log and "app.opened" in log, log[-300:])
    ok("but not what it wrote", "hello" not in log)
    ask("mcp", "set", on=False); ok("switched off, it’s out", "error" in http(hello, key)[1])
finally:
    for r in ask("apps", "running") if started and len(started) > 3 else []:
        try: ask("apps", "close", run=r["run"])
        except (RuntimeError, OSError, KeyError): pass
    for p in started: p.terminate()
    for p in started: p.wait()
if KEEP: subprocess.run(["cp", "-r", f"{T}/data", KEEP]); subprocess.run(["sh", "-c", f"cat {T}/*.out"])
sys.exit(bool(bad))
