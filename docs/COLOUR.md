# Colours, sizes and words

Good Idea's, and through it Apple's Human Interface Guidelines (Foundations). `ui/host/look.cpp` is where they live; `Look` is how a window asks.

| | Midnight Yellow | |
|---|---|---|
| Accent | `#FFF200` | “On”, and nothing else |
| Control | `#A9AFBA` | Buttons, their words in ink |
| Ground | `#23272E` | Windows |
| Sunken | `#1A1D23` | Lists |
| Ink | `#14171C` | Words on buttons and on yellow |
| Focus | `#F2F4F7` | The ring round what the keyboard has |

The other ten themes are turned from this one, as Good Idea's are. **Every word reads at 7:1** in all of them: where turning a colour would lose that, it's moved until it doesn't. `ui/host/test.cpp` checks.

- Words are 13 pt Inter; a control is 28 pt tall. Sizes go through `Look.px()`, so Text Size (100 to 200%) reaches everything.
- A change of state fades in 0.14 s. Switch it off in Settings › Appearance.
- The pictures in these pages are drawn from the windows, never by hand: `tools/pictures.py`.
- Never colour alone: what's on is also said to a screen reader, a warning has a sign.
- Buttons in Title Case, with “…” when more is asked. Everything else is a sentence. Curly quotes.
- A message says what happened, then what to do.
