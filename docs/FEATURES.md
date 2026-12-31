# What's done, and what isn't

**Done**: made, and checked by a test at every build or by using it, in a virtual computer. Not proof that it works on yours. **Made**: written and put in the system, but not yet tried on a real computer. **Partly**: some of it. **Not**: none of it. **Tried**: done from end to end in a virtual computer, not yet a real one.

KalibreOS has been built and tried on machines with no sound card, no graphics card and no thumb stick. **Nothing here has been measured on real hardware yet**, latency included.

## Sound

| Asked for | | |
|---|---|---|
| System-wide low-latency engine | Made | PipeWire from 64 samples, automatic. One buffer that size lasts 1.3 ms at 48 kHz; the whole delay, in and out through an interface, is longer and **hasn't been measured**. |
| Settings that are what they say | Done | The rate and buffer are kept only once the engine has them, and the sound panel says when a device runs at something else. Tried against a real PipeWire, with no real interface. |
| Recording Lock | Done | Switched on by hand. It doesn't know by itself that you're recording, and other work (looking through files, updates) isn't held back by it. |
| Measured delay, in and out | Made | With a cable, in Settings › Sound. Right to the sample over software cables of a known length, at every build; **no real interface has been measured yet**. |
| ASIO's equal | Done | One graph for all; an interface's channels straight through. A Windows app is made to play by ASIO at every build, at the engine's own 64 samples. 64-bit apps only. |
| Sample-accurate sound between apps | Done | Connections, remembered and made again. |
| Universal MIDI, MIDI 2.0 | Made | In the kernel, the sequencer and PipeWire. Few apps speak it yet. |
| Plug-ins in Kalibre | Done | One made for another Linux is found, loads and draws itself. |
| System-wide plug-ins | Partly | VST3, LV2 and VST2 open on their own. CLAP in Kalibre only. Windows plug-ins by yabridge, set up by hand. |
| Shared resources, devices looked after | Done | |
| Deterministic scheduling | Made | A real-time kernel (PREEMPT_RT), and sound's interrupts and threads first (0004). |

## Safety

| Asked for | | |
|---|---|---|
| Every app sandboxed | Done | Flathub's and containers have their own walls. Windows and other X11 apps could watch each other; no other app is let onto X11 (0007). |
| Explicit permissions | Done | Files, microphone, camera, network. |
| No recording without permission | Done | Checked by attacking it at every build. |
| Verified updates | Made | **Off until your key is made**: see below. Signed, checked, older builds refused. No update has reached a real computer. |
| Installing on the right drive | Done | Known by its serial number, not its place, and looked at again as it's taken. One in use is refused. The checks are tested; the whole of it hasn't been done again in a virtual computer since. |
| Automatic going back | Tried | A broken update was tried three times, then the build before came back by itself. |
| Hardware-backed encryption | Tried | On an installed drive: LUKS2 and the TPM. A stick isn't encrypted. Without a TPM, the password is asked for at start-up as well as at the lock screen. |
| Reproducible configurations | Done | |
| Activity auditing | Partly | Apps, permissions, sound, the AI and the system. Not each file an app opens. |
| Secure Boot | Not | Has to be off. |

## Shape

| Asked for | | |
|---|---|---|
| Microkernel | **Not** | Linux, with the idea kept above it (0002). |
| Services isolated from one another | Done | |
| Drivers isolated from one another | **Not** | They're in Linux's kernel (0002). |
| Every part replaceable | Made | 0009. |
| Same on every maker's hardware | Made | Intel, AMD and Nvidia PCs. Not Macs. |
| Apps can't destabilise the system | Done | Walls, and caps on memory, processes and sound threads. |

## Files

| Asked for | | |
|---|---|---|
| Folders | Done | |
| Kinds (a drum loop, an invoice) | Done | Music and paperwork, in English. |
| Connections (projects, people, apps, dates, what uses what) | Done | |
| Viewing without opening | Done | Sound, film, pictures, PDF, MIDI, text, Kalibre songs. Not Word or Excel files. |
| Opening `.zip` files | **Not** | Workshop can. |

## Apps

| | | |
|---|---|---|
| Native, Linux (AppImage), web | Made | |
| Windows | Tried | Wine. Many apps work; copy-protected ones often don't. One that needs other files beside its `.exe`, with no installer, won't find them. |
| Flathub | Done | Each app is proved to be Flathub's before it's let in. |
| Containers to build software in | Tried | Each sees only its own folder in Workshops. |
| Kalibre | Done | Comes with it. MIDI files are opened from inside Kalibre, not from the Explorer. |

## The desk

| | | |
|---|---|---|
| Bar on the left, Explorer, Settings | Done | |
| House style, HIG Foundations | Done | 20 themes, the same as Kalibre’s, four text sizes, every word at 7:1. |
| Theme Creator | Made | Your own themes, in Settings › Appearance; Kalibre reads the same files. |
| MCP in the bar | Done | Tools, the screen, the mouse and the keyboard. [AGENTS.md](AGENTS.md) |
| Screen reader | Partly | Everything has a name and a role; no reader comes with it yet. |
| More than one screen | Partly | The bar is on one. No page to arrange them. |
| Themes | Partly | The titles on windows stay house grey in every theme. |
| Screen brightness, volume keys | Made | |

## Yours to do

- **Computers set up before the key.** The key for updates was made on 31 December 2026. A computer with an earlier build on it has no key, so **it can never update itself**: write a newer build to the stick, or install it again.
- **Keep the key's secret half safe.** Without it, computers with KalibreOS on them can't be updated. Never make a second key.
