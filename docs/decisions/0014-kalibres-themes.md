# 0014. Kalibre’s themes, and one’s own

## Asked
Kalibre 1.1.0's twenty themes and its Theme Creator, here too.

## Decision
The colours are Kalibre's, written out whole in `ui/host/themes.cpp`, not turned from the first theme by a hue as they were: Kalibre's own are no longer made that way. The first eleven keep their places but for the fifth, so a choice made before is still the same theme: Porcelain is gone, and Silver Lagoon, light too, has its place (Kalibre's decision 0245). A choice is kept by name now.

A made theme is fifteen colours in a `.kalibretheme` file, Kalibre's format, in `Themes` beside `look.json`. The sums that turn them into a whole look are Kalibre's (its decision 0244), to the last bit: checked over 1,000 random themes. KalibreOS draws with eleven of the fifteen; the other four (armed tracks and meters) are kept in the file for Kalibre, and not asked about here.

Three things are KalibreOS's alone, worked out from the rest: the bar, and the marks for sound and MIDI.

While one is being made, only the Settings window wears it. The bar and the Explorer follow once it's saved. Closing Settings in the middle keeps it.

`look.json` also says whether the theme is light, as `kos-apps` tells apps which to be and can't know every theme.

## What it costs
- The same sums are in two places, here and in Kalibre. A change there has to be made here.
- Kalibre inside KalibreOS keeps its own choice of theme, and its own folder of made ones: it's behind its walls.
