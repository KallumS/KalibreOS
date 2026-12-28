// The themes: Kalibre's twenty-one, colour for colour (its Theme.cpp), and one
// made from fifteen colours the musician picks, by Kalibre's own sums (its
// decision 0244), so a theme looks the same in both and its file is a theme in
// both. No Qt here: colours are 0xRRGGBB.
#pragma once
#include <array>
#include <optional>
#include <string>
#include <vector>

namespace themes
{
using Rgb = unsigned;

struct Palette
{
    std::string name;
    bool light;
    Rgb accent, accentHover, accentHeld, control, controlHover, controlHeld, ink, roll, sunken, lane, frameHover, ground, raised, rule,
        scrollGrab, edge, text, textDim, textOnRaised, warnText, warn, focus, armAudio, armMidi, meterGreen, meterAmber;
    Rgb bar = 0, audio = 0, midi = 0; // KalibreOS's own
};

const std::vector<Palette>& builtIn();

// A theme of the musician's own: what was picked, kept as picked.
struct Making
{
    enum Part { window, editors, menus, lines, buttons, highlight, words, quietWords, warnings, line, recording, armAudio, armMidi, meter, loud, count };
    struct Said { const char* key; const char* name; const char* tip; bool here; }; // here: KalibreOS draws with it. The rest are Kalibre's, and kept
    static const Said& said (int part);
    std::string name;
    std::array<Rgb, count> colours {};
    bool operator== (const Making&) const = default;
};
Palette made (const Making&);       // what's drawn: moved where words couldn't be read
Making makingOf (const Palette&);   // to begin one from another
std::string text (const Making&);   // its file: a line of words for each
std::optional<Making> read (const std::string&);
std::optional<Rgb> colour (std::string typed);
std::string hex (Rgb);

double contrast (Rgb, Rgb);
} // namespace themes
