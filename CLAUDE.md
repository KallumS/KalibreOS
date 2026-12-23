# KalibreOS

An audio operating system: NixOS and Linux underneath, KalibreOS's own services (`services/`, Rust) and windows (`ui/`, Qt Quick) on top. Made for one musician, who is not a developer: explain in plain words, show renders of what changed, and make sure every change reaches them as CI's image (Actions > Build).

Kalibre's values are KalibreOS's (0001). When two things pull apart, the one nearer the top of that list wins.

## Where the reasons are

- [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md): the shape, how sound flows, rules easy to break. Start here.
- [`docs/decisions/`](docs/decisions/README.md): one record per choice, by number.
- [`docs/FEATURES.md`](docs/FEATURES.md): what's done, partly done, and not. Keep it true.
- [`docs/USER-GUIDE.md`](docs/USER-GUIDE.md): for the musician. Change it when what they see or press changes.
- [`docs/AGENTS.md`](docs/AGENTS.md): what an AI can do through MCP.
- [`docs/COLOUR.md`](docs/COLOUR.md): colours, sizes, words.
- [`docs/CHANGES.md`](docs/CHANGES.md): a line for every change.
- [`docs/apple-hig-review.md`](docs/apple-hig-review.md): the windows against Apple's Foundations.
- [`docs/sessions/`](docs/sessions/): one log per working session.

## Working on it

- `nix develop -c tools/test.sh` runs every check. `tools/test-sound.sh` attacks the walls round sound by itself; `tools/test-asio.sh` plays from a Windows app; `tools/test-ai.py` lets an AI in and opens an app, with the real services.
- `tools/try.py` starts an image in a virtual computer, photographs its screen, and types and clicks.
- `kos-ui render PART OUT.png [WxH] [JSON]` draws a window to a file. Look at it after every change to a window, in Porcelain (light) and at 150% as well.
- `python3 tools/demo_home.py FOLDER` makes a made-up musician's Home to try things on.
- `nix build .#image` makes the image. The kernel takes over an hour the first time.

## Rules

- A bug gets a test that fails first.
- A new service is one program with one job, walled in `system/services.nix`. Only `kos-system` is privileged. Don't add to it what could go elsewhere.
- Colours come from `Look` only. Words read at 7:1 in every theme (the test says so). Yellow (the accent) means “on” and nothing else.
- Words on screen: what happened, then what to do. Buttons In Title Case, “…” when more is asked. Curly quotes.
- Nothing important at the bottom of the screen.
- Everything an app, the system or an AI does that matters is logged with `kos_bus::log`.
