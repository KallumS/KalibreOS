# Changes

Newest first. KalibreOS is numbered by build.

## The next build

- **The real delay, measured**: Settings › Sound › Delay, with a cable from an output of your interface to an input.
- **Recording Lock**, in the sound panel and Settings › Sound: the buffer and rate stay as they are during a take.
- **Installing asks about the drive by name, size and serial number.**
- The sound panel says when an interface isn't running at the rate or buffer you chose.
- What was called the delay is now called what it is: how long one buffer lasts. The delay you hear is longer.

**Safer**

- Updates have a key, so a build can be released and computers can check that an update is ours. A computer with an earlier build on it has no key, and needs this one written to the stick or installed again.
- An app is given the door to X11, where programs can watch each other's windows and keys, only if it can't draw a window without it: Kalibre, Windows programs, plug-ins' windows and Linux programs you add. Browser, Player and Text Editor no longer have it (0007).

**Mended**

- **Installing could have erased the wrong drive**, if the one chosen was taken out and another put in its place. A drive in use for something else could be chosen too.
- A rate or buffer the sound engine refused was shown as if it had been set.
- The automatic buffer missed clicks when an app closed at the same moment, and all of them in a song playing by JACK's transport.
- A build could be released with a failed check, or with no key for updates.

## Build 41

- **Kalibre 1.1.0**, from its working branch (d0be1b7), as it isn't released yet: its Theme Manager, twenty themes, and instruments that come in with a DAWproject.
- **20 themes**, the same as Kalibre's, each shown as a small picture in Settings › Appearance. The first eleven are more unlike each other than they were, and Porcelain is gone.
- **Make your own theme**: New Theme… in Settings › Appearance. Kalibre uses the same files.

**Mended**

- Apps were told the desk was dark in any light theme but one.
- Small words on a chosen row could be hard to read in some themes.

## Build 34

- **Kalibre 1.0.0**, with its new start screen.

**Mended**

- If the bar ever had to start again, open windows ended up partly under it, blank, or gone.

## Build 30

- Kalibre is the one from its working branch, `claude/uat-gpl-v3` (264c224), 45 changes newer than its `main`. It has its own look back without help.

## Build 29

**Mended**

- The Explorer froze when Folders was pressed after Kinds, or on the way back from a search.
- Kalibre couldn't see any plug-in.
- Kalibre's menus (File, Edit…) didn't open until something had been right-clicked.
- Kalibre and other apps didn't fill the desk.
- Double-clicking a Windows or Linux program did nothing. Now it's added, and opens.
- Flathub apps couldn't be added by name, or removed.
- **Flathub apps would have come in unproved.** Each is checked against Flathub's key now, on sticks that ran an earlier build too.
- An AI's clicks mostly missed Kalibre and Windows programs, and its first keys could be lost.
- An AI run in Workshop couldn't reach KalibreOS.

**New**

- A **Plug-ins** folder in Home, for VST3, CLAP and LV2. Plug-ins made for other Linuxes find what they need.
- The user guide, rewritten with pictures throughout; an illustrated install page; a page on building and changing KalibreOS; the whole conversation that made it, in `sessions/`.

## 23 December 2026

- The first of it: the kernel, the sound engine and its walls, apps of every kind behind theirs, permissions, the activity log, files known by hearing and reading them, updates that are signed and undo themselves, the installer, MCP, and the desk: the bar, the Explorer and Settings.
- Installed, updated and broken on purpose in a virtual computer, and mended where that showed it wanting (`sessions/2026-12-23.md`).
