# Colours, sizes and words

Good Idea's, and through it Apple's Human Interface Guidelines (Foundations). `ui/host/themes.cpp` is where they live; `Look` is how a window asks.

| | Midnight Yellow | |
|---|---|---|
| Accent | `#FFF200` | “On”, and nothing else |
| Control | `#A9AFBA` | Buttons, their words in ink |
| Ground | `#23272E` | Windows |
| Sunken | `#1A1D23` | Lists |
| Ink | `#14171C` | Words on buttons and on yellow |
| Focus | `#F2F4F7` | The ring round what the keyboard has |

There are 20 themes, Kalibre's own, colour for colour. Five are light. A musician can make more in Settings › Appearance: eleven colours picked, the rest worked out by Kalibre's sums, so one file is the same theme in both. [0014](decisions/0014-kalibres-themes.md)

**Every word reads at 7:1** in all of them, made ones too: a colour that would lose that is moved until it doesn't. `ui/host/test.cpp` checks, with 2,000 made at random.

- Words are 13 pt Inter; a control is 28 pt tall. Sizes go through `Look.px()`, so Text Size (100 to 200%) reaches everything.
- A change of state fades in 0.14 s. Switch it off in Settings › Appearance.
- The pictures in these pages are drawn from the windows, never by hand: `tools/pictures.py`.
- Never colour alone: what's on is also said to a screen reader, a warning has a sign.
- Buttons in Title Case, with “…” when more is asked. Everything else is a sentence. Curly quotes.
- A message says what happened, then what to do.
