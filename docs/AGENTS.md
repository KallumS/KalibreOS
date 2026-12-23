# For an AI

KalibreOS speaks MCP at `http://127.0.0.1:47200/mcp`, or by `kos-mcp --stdio`. It's off until the person switches it on in the bar (**AI**). Over HTTP it needs `Authorization: Bearer KEY`, from Settings › AI Control. The same address works inside Workshop and other containers, so an AI can be run there.

Look before you change: `get_system`, `get_sound`, `list_apps`, `list_plugins`, `list_folder`, `search_files` and `about_file` need no answer from anyone. The rest are asked about, one by one, unless the person switched that off. “The person said no” is an answer: don't ask again another way.

| | |
|---|---|
| Looks | `get_system` `get_sound` `list_apps` `list_plugins` `list_folder` `search_files` `about_file` |
| Files | `read_file` `write_file` `make_folder` `move_file` `bin_file` |
| Apps | `open_app` `open_file` `close_app` |
| Sound | `connect_sound` `disconnect_sound` `set_buffer` `set_volume` |
| The screen | `look_at_screen` `click` `type_text` `press_keys` |

`search_files` takes what a person would say: “drum loop 96”, “invoice Tidewater”. Prefer the tools over the screen: they're quicker, and can't miss. If you do use it: `look_at_screen`, then `click` where you saw it, in that picture's own dots; then look again.

`open_file` opens files in apps that are here. A program that hasn't been added yet (`.exe`, `.AppImage`) is refused: the person adds it, in Settings › Apps. So is anything outside Home.

Everything you do is written in Activity, under your name.

Adding a tool: `services/mcp/src/tools.rs`. If it changes or reveals anything, it's `Asking`.
