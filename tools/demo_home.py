#!/usr/bin/env python3
"""Makes a Home full of made-up music work, for the tests and the pictures.

    tools/demo_home.py FOLDER

Everything in it is made here (nothing is anyone's): loops at known tempos,
a song that uses them, an invoice, lyrics, a cover, a film. Needs ffmpeg and
ImageMagick.
"""
import json, math, os, random, struct, subprocess, sys, wave
from pathlib import Path

RATE = 44100
random.seed(4)


def write(path, x):
    path.parent.mkdir(parents=True, exist_ok=True)
    top = max(1e-9, max(abs(v) for v in x)) * 1.1
    with wave.open(str(path), "wb") as w:
        w.setparams((1, 2, RATE, 0, "NONE", ""))
        w.writeframes(b"".join(struct.pack("<h", int(v / top * 32767)) for v in x))


def add(x, at, sound, secs):
    i0 = int(at * RATE)
    for i in range(i0, min(len(x), i0 + int(secs * RATE))):
        x[i] += sound((i - i0) / RATE)


kick = lambda t: math.sin(math.tau * (50 * t + 2.6 * (1 - math.exp(-t * 30)))) * math.exp(-t * 9)
snare = lambda t: (0.5 * random.uniform(-1, 1) + 0.4 * math.sin(math.tau * 190 * t)) * math.exp(-t * 18)
noise = [0.0, 0.0]


def hat(t):
    # Noise with its low end taken out: each step less the last two.
    n = random.uniform(-1, 1)
    out = n - 2 * noise[0] + noise[1]
    noise[:] = [n, noise[0]]
    return 0.1 * out * math.exp(-t * 60)


def tone(hz):
    return lambda t: sum(math.sin(math.tau * hz * k * t) / k for k in range(1, 5)) * 0.3 * math.exp(-t * 1.5)


def drums(bpm, bars):
    beat = 60 / bpm
    x = [0.0] * int(bars * 4 * beat * RATE)
    for b in range(bars * 4):
        add(x, b * beat, snare if b % 2 else kick, 0.4)
        add(x, b * beat, hat, 0.1)
        add(x, (b + 0.5) * beat, hat, 0.1)
    return x


def melody(notes, step):
    x = [0.0] * int(len(notes) * step * RATE)
    for i, n in enumerate(notes):
        add(x, i * step, tone(440 * 2 ** ((n - 69) / 12)), 1.2)
    return x


def one(sound, secs):
    x = [0.0] * int(secs * RATE)
    add(x, 0, sound, secs)
    return x


def midi(path, notes, bpm=96):
    """notes: (start, length, pitch, velocity) in beats"""
    ev = [(0, bytes([0xFF, 0x51, 3]) + int(60e6 / bpm).to_bytes(3, "big"))]
    for s, l, p, v in notes:
        ev += [(int(s * 480), bytes([0x90, p, v])), (int((s + l) * 480), bytes([0x80, p, 0]))]
    ev.sort(key=lambda e: (e[0], e[1][0] == 0x90))
    out, now = b"", 0
    for t, e in ev:
        d, now = t - now, t
        v = bytes([d & 127])
        while d := d >> 7:
            v = bytes([d & 127 | 128]) + v
        out += v + e
    out += b"\0\xff\x2f\0"
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_bytes(b"MThd" + struct.pack(">IHHH", 6, 0, 1, 480) + b"MTrk" + struct.pack(">I", len(out)) + out)


def pdf(path, title, lines, author):
    text = "BT /F2 26 Tf 60 770 Td (%s) Tj ET\n" % title
    y = 720
    for l in lines:
        text += "BT /F1 12 Tf 60 %d Td (%s) Tj ET\n" % (y, l.replace("(", "\\(").replace(")", "\\)"))
        y -= 22
    text = text.encode("cp1252")
    objs = [
        b"<< /Type /Catalog /Pages 2 0 R >>",
        b"<< /Type /Pages /Kids [3 0 R] /Count 1 >>",
        b"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 595 842] /Contents 4 0 R /Resources << /Font << /F1 5 0 R /F2 6 0 R >> >> >>",
        b"<< /Length %d >>\nstream\n" % len(text) + text + b"endstream",
        b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>",
        b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica-Bold /Encoding /WinAnsiEncoding >>",
        b"<< /Author (%s) /Title (%s) >>" % (author.encode(), title.encode()),
    ]
    out, at = b"%PDF-1.4\n", []
    for i, o in enumerate(objs, 1):
        at.append(len(out))
        out += b"%d 0 obj\n" % i + o + b"\nendobj\n"
    x = len(out)
    out += b"xref\n0 %d\n0000000000 65535 f \n" % (len(objs) + 1) + b"".join(b"%010d 00000 n \n" % a for a in at)
    out += b"trailer << /Size %d /Root 1 0 R /Info 7 0 R >>\nstartxref\n%d\n%%%%EOF\n" % (len(objs) + 1, x)
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_bytes(out)


def main(home):
    music, song = home / "Music", home / "Music/Harbour Lights"
    write(song / "Audio/drums main.wav", drums(96, 2))
    keys = [57, 60, 64, 69, 67, 64, 60, 64, 53, 57, 60, 65, 64, 60, 57, 52]
    write(song / "Audio/keys idea.wav", melody(keys, 60 / 96 / 2))
    pack = music / "Samples/Tape Kit"
    write(pack / "brk_04.wav", drums(140, 2))
    write(pack / "deep one.wav", one(kick, 0.9))
    write(pack / "crack.wav", one(snare, 0.4))
    write(pack / "tick.wav", one(hat, 0.2))
    write(pack / "pluck A.wav", one(tone(220), 1.8))
    midi(song / "Bass line.mid", [(i / 2, 0.45, p - 24, 70 + 8 * (i % 4)) for i, p in enumerate(keys * 2)])
    (song / "Lyrics.txt").write_text("[Verse 1]\nHarbour lights are burning low\nCount the boats that come and go\n\n[Chorus]\nBring me home\n")
    (song / "Harbour Lights.kalibre").write_text(json.dumps({
        "kalibre": 1, "name": "Harbour Lights",
        "tracks": [
            {"name": n, "kind": k, "clips": [{"file": f}] if f else []}
            for n, k, f in [("Drums", "audio", "Audio/drums main.wav"), ("Keys", "audio", "Audio/keys idea.wav"), ("Bass", "midi", None),
                            ("Crack", "audio", str(pack / "crack.wav")), ("Voice", "audio", None), ("Strings", "folder", None)]
        ]}, indent=1))
    pdf(home / "Documents/Scan 0042.pdf", "INVOICE", [
        "Tidewater Strings", "", "Invoice number: 1042", "Due date: 14 January 2027", "Bill to: Harbour Lights session", "",
        "String quartet, three hours        £450.00", "VAT        £90.00", "", "Amount due: £540.00"], "Tidewater Strings")
    pdf(home / "Documents/Session agreement.pdf", "AGREEMENT", [
        "This Agreement is made between the parties named below.", "The Licensor shall grant the Licensee the recordings.", "Governing law: England and Wales."], "Tidewater Strings")
    pics = home / "Pictures"
    pics.mkdir(parents=True, exist_ok=True)
    run = lambda *a: subprocess.run(a, check=True, stdout=subprocess.DEVNULL)
    run("magick", "-size", "1200x1200", "gradient:#0B2740-#F0A35E", "-fill", "#FBE3B5", "-draw", "circle 600,560 600,380", "-fill", "#0B2740",
        "-draw", "rectangle 0,820 1200,1200", str(song / "Cover.png"))
    run("magick", "-size", "1600x1000", "plasma:#20405a-#d8b98f", "-blur", "0x12", str(pics / "Quay at dusk.jpg"))
    (home / "Videos").mkdir(exist_ok=True)
    run("ffmpeg", "-v", "error", "-y", "-f", "lavfi", "-i", "gradients=s=960x540:c0=#0B2740:c1=#F0A35E:x0=0:y0=0:x1=960:y1=540:d=4:speed=0.02", "-f", "lavfi", "-i", "sine=220:d=4",
        "-c:v", "libx264", "-pix_fmt", "yuv420p", "-c:a", "aac", "-shortest", str(home / "Videos/Teaser.mp4"))
    run("ffmpeg", "-v", "error", "-y", "-stream_loop", "24", "-i", str(song / "Audio/drums main.wav"), "-metadata", "artist=Tidewater", "-metadata", "title=Harbour Lights",
        "-b:a", "160k", str(music / "Harbour Lights (rough mix).mp3"))
    (home / "Downloads").mkdir(exist_ok=True)
    (home / "Downloads/notes.md").write_text("Ask about the second microphone.\n")


if __name__ == "__main__":
    main(Path(sys.argv[1]).resolve())
