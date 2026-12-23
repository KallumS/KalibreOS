#!/usr/bin/env python3
"""Starts an image in a virtual computer, and drives it.

  try.py start IMAGE FOLDER                starts it; FOLDER keeps its disk, log and socket
  try.py start IMAGE FOLDER --drive        with an empty 24 GB drive in it too, to install on
  try.py start - FOLDER                    from that drive, with the stick taken out
                                           (with swtpm about, it has a security chip too)
  try.py picture FOLDER OUT.png            what's on its screen
  try.py wait FOLDER [SECONDS]             until the bar is up; fails if it isn't in time
  try.py key FOLDER ctrl-alt-f2            presses keys
  try.py type FOLDER "words"               types
  try.py click FOLDER X Y                  clicks (of 1280 by 800)
  try.py say FOLDER "words"                types on its serial line (the drive's password, on a trial image)
  try.py stop FOLDER

Without /dev/kvm every instruction is imitated: a start takes minutes, and
nothing about speed or sound can be learned from it.
"""
import json, os, shutil, socket, subprocess, sys, time

def ask(folder, name, **args):
    s = socket.socket(socket.AF_UNIX); s.connect(f"{folder}/qmp"); f = s.makefile("rw")
    f.readline()
    for c in ({"execute": "qmp_capabilities"}, {"execute": name, "arguments": args}):
        f.write(json.dumps(c) + "\n"); f.flush()
        while True:
            r = json.loads(f.readline())
            if "return" in r or "error" in r: break
    if "error" in r: sys.exit(r["error"]["desc"])

def keys(folder, combo):
    ask(folder, "send-key", keys=[{"type": "qcode", "data": k} for k in combo.split("-")])

def bar_is_up(folder):
    """The bar's own colours: its ground down the left edge, and pale words on it."""
    shot = f"{folder}/now.ppm"
    ask(folder, "screendump", filename=os.path.abspath(shot)); time.sleep(0.3)
    data = open(shot, "rb").read(); head = data.split(b"\n", 3)
    if len(head) < 4 or head[0] != b"P6": return False
    w, h = map(int, head[1].split()); at = lambda x, y: tuple(head[3][3 * (y * w + x):][:3])
    like = lambda c, d: all(abs(a - b) < 12 for a, b in zip(c, d))
    ground = all(like(at(3, y), (0x1B, 0x1F, 0x25)) for y in (5, h // 2, h - 5))
    return ground and any(min(at(x, y)) > 180 for y in range(5, 60) for x in range(10, 66))

def wait(folder, seconds=600):
    until = time.time() + float(seconds)
    while time.time() < until:
        try:
            if bar_is_up(folder): return print("The desk is up.")
        except (FileNotFoundError, ConnectionError): pass # not switched on yet
        time.sleep(3)
    sys.exit("The desk never came up.")

def chip(folder):
    if not shutil.which("swtpm"): return []
    os.makedirs(f"{folder}/chip", exist_ok=True)
    subprocess.run(["swtpm", "socket", "--tpm2", "--daemon", "--terminate", "--tpmstate", f"dir={folder}/chip", "--ctrl", f"type=unixio,path={folder}/chip.sock"], check=True)
    return ["-chardev", f"socket,id=chip,path={folder}/chip.sock", "-tpmdev", "emulator,id=chip,chardev=chip", "-device", "tpm-crb,tpmdev=chip"]

def start(image, folder, drive=""):
    os.makedirs(folder, exist_ok=True)
    disk, inside = f"{folder}/disk.qcow2", f"{folder}/drive.qcow2"
    if drive and not os.path.exists(inside):
        subprocess.run(["qemu-img", "create", "-q", "-f", "qcow2", inside, "24G"], check=True)
    if image != "-" and not os.path.exists(disk):
        subprocess.run(["qemu-img", "create", "-q", "-f", "qcow2", "-b", os.path.realpath(image), "-F", "raw", disk, "24G"], check=True)
    qemu = os.path.dirname(os.path.dirname(os.path.realpath(subprocess.check_output(["sh", "-c", "command -v qemu-system-x86_64"], text=True).strip())))
    code = f"{qemu}/share/qemu/edk2-x86_64-code.fd"
    if not os.path.exists(f"{folder}/vars.fd"):
        open(f"{folder}/vars.fd", "wb").write(open(f"{qemu}/share/qemu/edk2-i386-vars.fd", "rb").read())
    kvm = os.access("/dev/kvm", os.W_OK)
    subprocess.Popen(["qemu-system-x86_64", "-machine", "q35", "-m", "4096", "-smp", "4",
        *(["-accel", "kvm", "-cpu", "host"] if kvm else ["-accel", "tcg,thread=multi,tb-size=1024", "-cpu", "max"]),
        "-drive", f"if=pflash,format=raw,readonly=on,file={code}", "-drive", f"if=pflash,format=raw,file={folder}/vars.fd",
        "-device", "qemu-xhci",
        *(["-drive", f"if=none,id=stick,format=qcow2,file={disk}", "-device", "usb-storage,drive=stick,bootindex=1"] if image != "-" else []),
        *(["-drive", f"if=none,id=inside,format=qcow2,file={inside}", "-device", "nvme,serial=inside,drive=inside,bootindex=2"] if drive or image == "-" else []),
        "-device", "usb-tablet", "-device", "usb-kbd", "-device", "virtio-vga,xres=1280,yres=800", "-display", "none",
        "-device", "intel-hda", "-device", "hda-duplex,audiodev=a", "-audiodev", "none,id=a",
        "-nic", "user,model=virtio-net-pci", "-chardev", f"socket,id=line,path={folder}/line,server=on,wait=off,logfile={folder}/serial.log,logappend=on", "-serial", "chardev:line", "-qmp", f"unix:{folder}/qmp,server,nowait", *chip(folder),
        "-pidfile", f"{folder}/pid"], stdout=open(f"{folder}/qemu.log", "w"), stderr=subprocess.STDOUT, start_new_session=True)

def main(what, *a):
    if what == "start": start(a[0], a[1], "--drive" in a)
    elif what == "picture":
        ask(a[0], "screendump", filename=os.path.abspath(a[1]), format="png"); time.sleep(0.5)
    elif what == "wait": wait(*a)
    elif what == "say":
        s = socket.socket(socket.AF_UNIX); s.connect(f"{a[0]}/line"); s.sendall((a[1] + "\n").encode()); time.sleep(1)
    elif what == "key": keys(a[0], a[1])
    elif what == "type":
        named = {" ": "spc", "\n": "ret", "-": "minus", "/": "slash", ".": "dot", ",": "comma", "=": "equal", ";": "semicolon", "'": "apostrophe"}
        shifted = {"|": "backslash", "_": "minus", ":": "semicolon", ">": "dot", "~": "grave_accent", "&": "7", "*": "8", "$": "4", '"': "apostrophe", "(": "9", ")": "0"}
        for c in a[1]:
            keys(a[0], f"shift-{shifted[c]}" if c in shifted else f"shift-{c.lower()}" if c.isupper() else named.get(c, c)); time.sleep(0.15)
    elif what == "click":
        x, y = int(a[1]) * 32767 // 1280, int(a[2]) * 32767 // 800
        at = [{"type": "abs", "data": {"axis": k, "value": v}} for k, v in (("x", x), ("y", y))]
        ask(a[0], "input-send-event", events=at); time.sleep(0.3)
        for down in (True, False):
            ask(a[0], "input-send-event", events=[{"type": "btn", "data": {"down": down, "button": "left"}}]); time.sleep(0.2)
    elif what == "stop": ask(a[0], "quit")
    else: sys.exit(__doc__)

if __name__ == "__main__":
    if len(sys.argv) < 3: sys.exit(__doc__)
    main(*sys.argv[1:])
