# How KalibreOS is made

```
  Apps            Kalibre · Windows (Wine) · Linux · web · Flathub · containers · plug-ins alone
                  each behind its own walls (bubblewrap): no files, network, microphone or camera until allowed
  ───────────────────────────────────────────────────────────────────────────────────────────────
  The desk        kos-ui: the bar, Explorer, Settings            labwc: draws the windows
  Services        kos-audio  kos-apps  kos-permit  kos-index  kos-mcp        (as you, walled)
                  kos-log  (as nobody)          kos-system  (the one with privileges)
  Sound           PipeWire and WirePlumber: one graph, one clock
  ───────────────────────────────────────────────────────────────────────────────────────────────
  Underneath      NixOS: the whole system from one description
                  Linux 6.18, real-time (PREEMPT_RT), 1000 Hz, MIDI 2.0
```

## The pieces

| Piece | Where | Its one job |
|---|---|---|
| `kos-bus` | `services/bus` | How the pieces talk: JSON lines over Unix sockets. Not a program. |
| `kos-log` | `services/log` | Writes down what's done. Each line is sealed to the one before. |
| `kos-permit` | `services/permit` | Asks you, remembers what you said. No answer in two minutes is no. |
| `kos-apps` | `services/apps` | Opens every app, behind its walls. `sandbox.rs` is the whole of what an app can reach. |
| `kos-audio` | `services/audio` | The buffer, devices, connections. Never touches the sound itself. |
| `kos-index` | `services/index` | Gets to know your files, and shows them. |
| `kos-mcp` | `services/mcp` | Lets an AI in, if you say so. |
| `kos-system` | `services/system` | Updates, installing, networks, power. The only privileged one. |
| `kos-ui` | `ui/` | Everything you see. Asks the services, and tidies your files; nothing else. |

They're started and walled by `system/services.nix`. What each can be asked is in [DEVELOPING.md](DEVELOPING.md#how-the-pieces-talk).

Any of them can fall over and be started again without the others noticing. Any can be replaced alone: put a program of the same name in `/var/lib/kalibre/parts` and it's run instead (0009).

## How an app opens

1. The bar, the Explorer or an AI asks `kos-apps` to open it.
2. `kos-apps` asks `kos-permit` about each thing it wants. What's been answered before isn't asked again.
3. It's given walls with only what was allowed: its own folder, a window, a sound door, the files it was opened with.
4. By kind, it's run directly, or by Wine (`kos-wine`), Chromium, Flatpak, podman (`kos-container`) or Carla (a plug-in alone).

Linux programs and plug-ins made elsewhere expect libraries in places NixOS hasn't got. `system/apps.nix` lists the ones they get (nix-ld).

## How sound flows

Every app, whatever it speaks, becomes a node in PipeWire's graph. Each cycle, the device's interrupt wakes the graph, every node runs once, in order, and the result goes out: apps joined to one another are in time to the sample, with nothing added.

- Priorities, highest first: sound's interrupts (90), PipeWire (88), an app's own sound threads (below 80), everything else. An app's sound thread that never rests for half a minute is stopped; sooner could be only a song too heavy for the buffer, which grows by itself.
- The buffer is `kos-audio`'s (`buffer.rs`): from 64 samples, doubled when blocks come late, tried smaller after ten quiet minutes. Recording Lock stops it.
- A rate or buffer is asked for, read back, then kept. PipeWire says nothing when it won't use one, so what it's really running at is read from `pw-top` each second (`top.rs`) and any difference is shown ([0015](decisions/0015-sound-settings-that-are-true.md)).
- The real delay is measured by one recorder with two sides: the hiss as sent, and as it comes back by a cable (`measure.rs`). Never time it by two programs' clocks. An AI isn't offered it, as it makes a noise and listens.
- Three doors: `pipewire-0` (KalibreOS's own), `kalibre/sound-record`, `kalibre/sound-play`. An app is given one of the last two, and PipeWire knows what it may do by which it came through. `system/audio/play-only.lua` holds that wall and `tools/test-sound.sh` attacks it.

## How it starts, updates and goes back

The image is a boot partition and a btrfs root. The initrd finds the root on the drive it was started from (by its partition type), so the same system runs from a stick or from an encrypted drive. Installing copies the running system over.

An update is a new system beside the old one. It's signed (Ed25519), every part's fingerprint is checked before any is used, and older builds are refused. It gets three tries to start well: `kos-system health` looks for the desk, the sound and the services. If they don't come, the computer starts again, and after the third the start-up menu picks the build before.

## Rules easy to break

- `sandbox.rs`: never hand an app one of KalibreOS's own sockets. Opening a file in an app gives it that file, not its folder.
- A program you double-click in the Explorer is added, then opened. An AI's `open_file` won't do that: only the Explorer sends `add`.
- A window that doesn't say what kind it is fills the desk (`system/desk/rc.xml`). Kalibre's is one. `tools/test-desk.py` holds the rules.
- The bar stays hidden until it's pinned to its edge (`Bar.qml`). Shown before, it's the whole screen for an instant, and every open window is squeezed to nothing.
- The Wayland door apps get (`kalibre/window`) marks them as apps. The real one lets a program watch the screen and type.
- `kos-index` reads files that could be made to attack it, so it does so inside walls with no network (`open.rs`).
- A drive is its serial number, not `/dev/sdb`: that name goes to whatever is plugged in next. `hold` in `kos-system` opens the drive before it looks at it again, so its place can't be given away.
- `kos-system`'s words from outside (names, drives, addresses) are checked before they're near a command. Passwords go in by a pipe, except to `nmcli`.
- `/boot` is found from the drive that was started, never by its name: with a stick in, there are two called KALIBRE-BOOT.
