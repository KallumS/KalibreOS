# 0007. Walls round every app

## Asked
Every app sandboxed by default; explicit permission for files, microphones, cameras and networks; apps unable to destabilise the system.

## Decision
An app opens in a computer of its own with nothing in it (bubblewrap), and is handed only what it was allowed. It always gets a window, sound out, and a folder of its own. It asks for the rest, with a reason, and no answer means no. A file you open in it is that file alone.

Memory and processes are capped, and its sound threads run below the engine's.

Sound needed its own wall, since every app shares one engine. An app that may only play comes in by its own door and is refused an input, another app's output and the speakers' monitor, whether it asks for them or joins itself up. `tools/test-sound.sh` tries each way.

## What it costs
- An app told no has to be opened again after you change your mind.
- MIDI devices aren't asked about.
- X11 apps share one X server and could watch each other's windows and keys. Wayland apps can't, and since 23 December 2026 they aren't given the door to X11 either: only Windows programs, plug-ins' windows, Linux programs someone adds, and an app that says `x11 = true` (Kalibre). Before, every app had it.
- Bluetooth, USB and other raw devices aren't offered to apps at all.
