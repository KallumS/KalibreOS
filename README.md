# KalibreOS

An operating system for making sound. It runs from a thumb stick on any PC, or lives on the PC's own drive. It's named after, and holds to the same values as, [Kalibre](https://github.com/KallumS/Kalibre), the DAW that comes with it: exactly right for one musician, and so maybe for others.

![The desk: the bar on the left edge, the sound panel, and an app asking to hear the microphone](docs/pictures/desk.png)

- **One sound engine for everything.** Windows ASIO, JACK, ALSA and PulseAudio apps all arrive at the same engine, on the same clock. It starts at a buffer of 64 samples and only goes up if the computer can't keep up.
- **Any app into any other**, in time to the sample, from one page.
- **Files that open where they are.** Waveforms, films, PDFs, MIDI and songs open in the list, without an app.
- **Files it understands.** It hears that `brk_04.wav` is a two-bar drum loop at 140 BPM, reads that a scan is an invoice for £540, and knows which song uses which take.
- **Every app behind walls.** An app starts with nothing, and asks before it hears, sees, connects or opens your folders.
- **Apps from everywhere**: Linux, Windows, the web, Flathub, and containers to build software in.
- **An AI can use it, if you say so**, from the bar, asking first and written down separately.
- **Updates that are proved, and undo themselves** if the computer doesn't start well after one.

![The Explorer, with a drum loop open in the list](docs/pictures/explorer.png)

**Getting it:** [docs/INSTALL.md](docs/INSTALL.md). **Using it:** [docs/USER-GUIDE.md](docs/USER-GUIDE.md). **Changing it:** [docs/DEVELOPING.md](docs/DEVELOPING.md). **Everything written about it:** [docs/](docs/README.md). **What's done and what isn't:** [docs/FEATURES.md](docs/FEATURES.md).

It's young, and nothing in it has been measured on real hardware yet. Try it from a stick before you trust it with a drive, and keep copies of your work elsewhere.

GPL v3. Linux, NixOS, PipeWire, labwc, Qt and Wine do the deep work, each under its own licence.
