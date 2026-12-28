#!/usr/bin/env python3
"""How windows open on the desk, with the real rules (system/desk/rc.xml), on
a screen that isn't there: apps fill it, Windows apps and dialogs don't. And
that an AI's clicks reach them, and that they make room for the bar.

  tools/test-desk.py          (nix develop brings what it needs)
"""
import os, shutil, subprocess, sys, tempfile, time
from Xlib import X, Xatom, display

repo = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
tmp = tempfile.TemporaryDirectory(); T = tmp.name
for d in ("run", "desk"): os.mkdir(f"{T}/{d}", 0o700)
shutil.copy(f"{repo}/system/desk/rc.xml", f"{T}/desk")
open(f"{T}/desk/autostart", "w").write(f'echo "$DISPLAY" > {T}/screen.part; mv {T}/screen.part {T}/screen\n')
env = dict(os.environ, HOME=T, XDG_RUNTIME_DIR=f"{T}/run", WLR_BACKENDS="headless", WLR_RENDERER="pixman", WLR_LIBINPUT_NO_DEVICES="1")
for k in ("DISPLAY", "WAYLAND_DISPLAY"): env.pop(k, None)
desk = subprocess.Popen(["labwc", "-C", f"{T}/desk"], env=env, stdout=open(f"{T}/log", "w"), stderr=subprocess.STDOUT)
bad = 0
try:
    until = time.time() + 20
    while not os.path.exists(f"{T}/screen"):
        if time.time() > until or desk.poll() is not None: sys.exit("WRONG the desk didn’t start:\n" + open(f"{T}/log").read()[-1500:])
        time.sleep(0.1)
    d = display.Display(open(f"{T}/screen").read().strip()); root = d.screen().root; whole = d.screen().width_in_pixels

    def opens(name=None, over=None):
        """How wide a window made 400 wide is, once the desk has placed it."""
        w = root.create_window(0, 0, 400, 300, 0, d.screen().root_depth, background_pixel=0x23272E, event_mask=X.ButtonPressMask)
        w.set_wm_name("A window")
        if name: w.set_wm_class(name, name)
        if over:
            w.set_wm_transient_for(over)
            w.change_property(d.intern_atom("_NET_WM_WINDOW_TYPE"), Xatom.ATOM, 32, [d.intern_atom("_NET_WM_WINDOW_TYPE_DIALOG")])
        w.map(); d.sync(); time.sleep(0.7)
        return w, w.get_geometry().width

    app, wide = opens("app")
    for what, saw, want in [("an app fills the desk", wide, whole), ("one with no name does too, as Kalibre’s hasn’t", opens()[1], whole),
                            ("a Windows app keeps its own size", opens("notepad.exe")[1], 400), ("a dialog keeps its own size", opens("app", app)[1], 400)]:
        right = abs(saw - want) < 8
        print(f"ok    {what}" if right else f"WRONG {what}: {saw} wide, not {want}"); bad += not right

    # Kalibre and Windows apps are X11 windows, which lose the clicks of a mouse that's gone at once.
    opens("app")   # the one in front
    env.update(WAYLAND_DISPLAY="wayland-0", PATH=f"{repo}/services/target/debug:" + env["PATH"])
    for i in range(5): subprocess.run(["kos-mcp", "--click", str(200 + 20 * i), "300", "left"], env=env, check=True); time.sleep(0.1)
    time.sleep(0.3); d.sync(); heard = 0
    while d.pending_events(): heard += d.next_event().type == X.ButtonPress
    print("ok    an AI’s clicks are felt" if heard == 5 else f"WRONG an AI’s clicks: {heard} of 5 were felt"); bad += heard != 5

    # A window open when the bar starts (it's started again if it ever stops) moves over for it. Twice, as that's what went wrong.
    front, _ = opens("app")
    ui = shutil.which("kos-ui") or subprocess.check_output(["nix", "build", f"{repo}#ui", "--no-link", "--print-out-paths"], text=True).strip() + "/bin/kos-ui"
    for when in ("starts", "starts again"):
        bar = subprocess.Popen([ui, "bar"], env=dict(env, QT_QPA_PLATFORM="wayland", QT_QUICK_BACKEND="software", KOS_RUN=f"{T}/run", QT_FORCE_STDERR_LOGGING="1"), stdout=open(f"{T}/bar", "w"), stderr=subprocess.STDOUT)
        until = time.time() + 15
        while time.time() < until and not whole - 200 < front.get_geometry().width < whole - 20: time.sleep(0.05)
        time.sleep(1); wide = front.get_geometry().width; left = front.translate_coords(root, 0, 0).x
        room = whole - 200 < wide < whole - 20 and abs(-left + wide - whole) < 8
        print(f"ok    a window makes room when the bar {when}" if room else f"WRONG when the bar {when}, a window is {wide} wide at {-left}, of {whole}"); bad += not room
        if not room: print(open(f"{T}/bar").read()[-1500:])
        bar.terminate(); bar.wait(); time.sleep(0.7)
finally: desk.terminate(); desk.wait()
sys.exit(bad > 0)
