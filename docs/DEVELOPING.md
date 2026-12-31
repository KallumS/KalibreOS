# Building and changing KalibreOS

For whoever changes it: a person or an AI. [ARCHITECTURE.md](ARCHITECTURE.md) says how the pieces fit, and which rules are easy to break; [CLAUDE.md](../CLAUDE.md) has the working rules.

You need a Linux computer, or a container, with [Nix](https://nixos.org/download/) and flakes switched on. Nothing else: `nix develop` brings the rest.

## Where things are

| | |
|---|---|
| `services/` | The services, in Rust. One folder each, and `bus`, which they share |
| `ui/qml/` | The windows: `Bar`, `Explorer`, `Settings`. `pages/` is Settings' pages, `parts/` the buttons, rows and panels they're made of |
| `ui/host/` | What the windows stand on, in C++: colours (`look.cpp`), files (`files.cpp`), talking to services (`bus.cpp`) |
| `system/` | The operating system, in Nix: start-up, kernel, sound, desk, services, safety, drivers, the image |
| `packages/` | How the services, the windows, Kalibre and the ASIO driver are built |
| `apps/` | The apps that come with it, a file each |
| `tools/` | Checks, pictures, releases |

`flake.nix` ties them together. `nix build .#NAME` makes one: `services` `ui` `kalibre` `asio` `kernel` `system` `image`.

## Checking a change

| | |
|---|---|
| `nix develop -c tools/test.sh` | Every check. A few minutes |
| `cd services && nix develop .. -c cargo test -p kos-audio` | One service |
| `tools/test-sound.sh` | Attacks the walls round sound: tries to record without permission |
| `tools/test-audio.sh` | Sets the rate and buffer in a real PipeWire, and sees whether what's said is true |
| `tools/test-ai.py` | Lets an AI in and opens an app, with the real services |
| `tools/test-asio.sh` | Plays from a Windows app by ASIO |
| `tools/test-desk.py` | How windows open, whether an AI's clicks reach them, and whether they make room for the bar |

Run the tools inside `nix develop`. A bug gets a test that fails first.

**See it.** `kos-ui render PART OUT.png [WIDTHxHEIGHT] [JSON]` draws any window to a file, with no desk. Look after every change, in Silver Lagoon and at 150% too.

**The guide's pictures** are drawn again by `nix develop -c tools/pictures.py`, on the made-up musician's files from `tools/demo_home.py`. Name some to draw only those.

**Start it**, in a virtual computer:

```
nix build .#image
tools/try.py start result/*.raw vm
tools/try.py wait vm
tools/try.py picture vm screen.png
tools/try.py stop vm
```

`try.py` also types, clicks and installs on an empty drive; its first lines say how. The kernel takes over an hour to build the first time, and Kalibre some minutes.

## Adding something

**An app that comes with it.** A file in `apps/`, and its package in `system/apps.nix`:

```toml
id = "org.example.Sampler"
name = "Sampler"
exec = ["sampler"]
about = "Plays samples."            # said in Settings
icon = "wave"                       # one of the names in ui/qml/parts/Icon.qml
opens = ["sfz"]                     # endings it opens
in_bar = true

[wants]                             # each is asked about, with this reason
microphone = "To record samples."
network = "To fetch new ones."
midi = true                         # these two aren't asked about
plugins = true                      # reads the Plug-ins folder
x11 = true                          # its window is an X11 one: only if it has no Wayland

[wants.files]
Music = "Your samples are kept there."
```

**A page in Settings.** `ui/qml/pages/NAME.qml`, and a line in `pages` in `ui/qml/Settings.qml`.

**A theme.** A line in `builtIn()` in `ui/host/themes.cpp`, always at the end, and the same one in Kalibre. The test refuses one whose words read at less than 7:1. [COLOUR.md](COLOUR.md)

**Something an AI can do.** An entry in `TOOLS` and its work in `use_tool`, both in `services/mcp/src/tools.rs`. If it changes or reveals anything, it's `Asking`.

**A service.** A program in `services/` that answers by `kos_bus::serve`, and its walls in `system/services.nix`. First ask whether one that's there should do it.

## How the pieces talk

A line of JSON, over a Unix socket named after the service, in `$XDG_RUNTIME_DIR/kalibre` (`kos-system` and `kos-log`, which everyone shares, are in `/run/kalibre`):

```
{"jsonrpc":"2.0","id":1,"method":"set_buffer","params":{"size":128}}
{"jsonrpc":"2.0","id":1,"result":true}
```

| Service | What it can be asked |
|---|---|
| `audio` | `state` `connect` `disconnect` `set_buffer` `set_rate` `set_lock` `measure` `set_default` `set_volume` `set_mute` |
| `apps` | `list` `open` `open_file` `running` `close` `add` `remove` `plugins` |
| `permit` | `list` `of` `set` `forget` `ask` `pending` `answer` |
| `index` | `kinds` `of_kind` `groups` `connected` `in_folder` `about` `search` `preview` `correct` `status` `scan` |
| `mcp` | `state` `set` |
| `log` | `append` `list` `verify` |
| `system` | `about` `check` `update` `go_back` `drives` `install` `restart` `turn_off` `sleep` `networks` `join` `leave` `bluetooth` `bluetooth_join` `zones` `set_zone` `read` |

Each also sends events (`changed`, `asking`, `progress` and others) to whoever is listening. No app is ever given one of these sockets.

## Swapping one part on a running computer

Put a program with the service's name in `/var/lib/kalibre/parts`, as the administrator, and it runs instead from that service's next start. Take it away and the original is back ([0009](decisions/0009-replaceable-parts.md)).

## Flathub's key

`system/apps/flathub.flatpakrepo` is Flathub's own file, key and all. That key ends in June 2027: before then, fetch the file again from `https://dl.flathub.org/repo/flathub.flatpakrepo` and check the fingerprint with someone other than the file.

## Builds and releases

Every push that touches more than words is checked by GitHub, made into an image, started in a virtual computer, and kept for 14 days under **Actions › Build › the run › Artifacts**, as `KalibreOS-NUMBER`.

A tag `build-NUMBER` makes a **release**: the image, and the signed update that computers with KalibreOS on them fetch. It needs every check to pass, and the key, made once by `tools/new-signing-key.sh`: without either there's no release.

## Keeping these pages true

Change what someone sees, and the guide and its pictures change with it. Everything gets a line in [CHANGES.md](CHANGES.md); [FEATURES.md](FEATURES.md) stays honest; a choice gets a record in [decisions/](decisions/README.md); a day's work gets a log in [sessions/](sessions/README.md). `tools/export-chat.py` writes a conversation with Claude Code out as a page there; `tools/check-docs.py` finds links and pictures that lead nowhere.
