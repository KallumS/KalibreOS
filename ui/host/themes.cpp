#include "themes.h"
#include <algorithm>
#include <cmath>
#include <cstdio>
#include <sstream>

namespace themes
{
namespace
{
// Kalibre's colour sums, to the last bit (its Draw.cpp).
struct Hsl { float h, s, l; };
int red (Rgb c) { return c >> 16 & 255; }
int green (Rgb c) { return c >> 8 & 255; }
int blue (Rgb c) { return c & 255; }
Rgb rgb (int r, int g, int b) { return unsigned (r) << 16 | unsigned (g) << 8 | unsigned (b); }
int byte (float v) { return int (std::nearbyint (std::clamp (v * 255.0f, 0.0f, 255.0f))); }

Hsl hslOf (Rgb c) // its strength left to reach()
{
    const int r = red (c), g = green (c), b = blue (c), hi = std::max ({ r, g, b }), lo = std::min ({ r, g, b });
    Hsl o { 0, 0, (float (hi + lo) / 2.0f) / 255.0f };
    if (o.l <= 0) return o;
    if (hi != lo)
    {
        const float per = 1.0f / float (hi - lo), fromR = float (hi - r) * per, fromG = float (hi - g) * per, fromB = float (hi - b) * per;
        o.h = (r == hi ? fromB - fromG : g == hi ? 2.0f + fromR - fromB : 4.0f + fromG - fromR) * (1.0f / 6.0f);
        if (o.h < 0) o.h += 1.0f;
    }
    return o;
}

Rgb fromHsl (Hsl c)
{
    const float top = c.l < 0.5f ? c.l * (1.0f + c.s) : c.l + c.s - c.l * c.s;
    if (top <= 0) return 0;
    const float bottom = 2.0f * c.l - top, at = ((c.h - std::floor (c.h)) * 360.0f) / 60.0f, across = at - std::floor (at);
    const float step = top * ((top - bottom) / top) * across;
    const int t = byte (top), b = byte (bottom), up = byte (bottom + step), down = byte (top - step);
    switch (std::min (int (at), 5))
    {
        case 0: return rgb (t, up, b);
        case 1: return rgb (down, t, b);
        case 2: return rgb (b, t, up);
        case 3: return rgb (b, down, t);
        case 4: return rgb (up, b, t);
        default: return rgb (t, b, down);
    }
}

Rgb mix (Rgb from, Rgb to, float share)
{
    const auto n = unsigned (std::nearbyint (share * 255.0f));
    // Red and blue at once, as Kalibre does: a borrow crosses from one to the other.
    const auto pair = [n] (unsigned a, unsigned b) { return (a + ((b - a) * n >> 8)) & 0xFF00FF; };
    return share <= 0 ? from : share >= 1 ? to : pair (from & 0xFF00FF, to & 0xFF00FF) | (pair (0xFF0000 | (from >> 8 & 255), 0xFF0000 | (to >> 8 & 255)) & 255) << 8;
}

Rgb darker (Rgb c, float amount)
{
    const float keep = 1.0f / (1.0f + amount);
    return rgb (int (keep * float (red (c))), int (keep * float (green (c))), int (keep * float (blue (c))));
}

double brightness (Rgb c)
{
    const auto lin = [] (int v) { const double s = v / 255.0; return s <= 0.04045 ? s / 12.92 : std::pow ((s + 0.055) / 1.055, 2.4); };
    return 0.2126 * lin (red (c)) + 0.7152 * lin (green (c)) + 0.0722 * lin (blue (c));
}

constexpr Rgb white = 0xFFFFFF, black = 0;

// Lighter or darker, its hue kept, until it reads on `on`.
Rgb reach (Rgb c, Rgb on, double least)
{
    bool up = brightness (c) >= brightness (on);
    if (contrast (up ? white : black, on) < least) up = ! up; // a middling grey: there's room one way only
    Hsl h = hslOf (c);
    // Kalibre's sums again: as strong as the colour is beside its brightest part, not its lightness.
    const int hi = std::max ({ red (c), green (c), blue (c) }), lo = std::min ({ red (c), green (c), blue (c) });
    h.s = hi > 0 ? float (hi - lo) / float (hi) : 0;
    for (int i = 0; i < 200 && contrast (c, on) < least; ++i)
    {
        h.l = std::clamp (h.l + (up ? 0.01f : -0.01f), 0.0f, 1.0f);
        c = fromHsl (h);
    }
    return c;
}

// Every word moved until it reads, as Kalibre does.
void readable (Palette& p)
{
    p.accentHover = mix (p.accent, white, 0.15f);
    p.accentHeld = darker (p.accent, 0.25f);
    for (const Rgb on : { p.ground, p.sunken, p.roll, p.raised, p.lane }) p.text = reach (p.text, on, 7.2);
    for (const Rgb on : { p.ground, p.sunken, p.lane }) p.textDim = reach (p.textDim, on, 7.1);
    p.textOnRaised = reach (p.textOnRaised, p.raised, 7.1);
    p.warnText = reach (p.warnText, p.ground, 7.1);
    for (const Rgb on : { p.control, p.accent, p.accentHover, p.armAudio, p.armMidi }) p.ink = reach (p.ink, on, 7.1);
    for (Rgb* fill : { &p.control, &p.accent, &p.accentHover, &p.armAudio, &p.armMidi }) *fill = reach (*fill, p.ink, 7.1);
    p.controlHeld = reach (p.controlHeld, p.ink, 4.6);
    p.edge = reach (p.edge, p.ground, 3.2);
    p.scrollGrab = reach (p.scrollGrab, p.sunken, 3.2);
}

// What KalibreOS has that Kalibre hasn't: the bar, a colour for sound and one
// for MIDI, and small words, warnings and edges on every ground. Midnight
// Yellow comes out as it went in.
Palette ours (Palette p)
{
    p.bar = p.name == "Midnight Yellow" ? 0x1B1F25 : mix (p.sunken, p.lane, 0.25f);
    p.audio = 0x6FA8DC;
    p.midi = 0x9DCB7A;
    for (const Rgb on : { p.ground, p.sunken, p.bar, p.roll })
    {
        p.textDim = reach (p.textDim, on, 7.05);
        p.warnText = reach (p.warnText, on, 7.05);
        for (Rgb* mark : { &p.edge, &p.audio, &p.midi }) *mark = reach (*mark, on, 3.1);
    }
    p.controlHover = reach (p.controlHover, p.ink, 7.05);
    p.accentHeld = reach (p.accentHeld, p.ink, 4.5);
    // A chosen row is filled with the lines' colour, and has words on it.
    for (int i = 0; i < 100 && contrast (p.text, p.rule) < 7.05; ++i) p.rule = mix (p.rule, p.light ? white : black, 0.04f);
    return p;
}
} // namespace

double contrast (Rgb a, Rgb b)
{
    const double x = brightness (a), y = brightness (b);
    return (std::max (x, y) + 0.05) / (std::min (x, y) + 0.05);
}

const std::vector<Palette>& builtIn()
{
    static const std::vector<Palette> all = []
    {
        // From Kalibre 1.1.0, in the order of themes.h.
        std::vector<Palette> v {
        { "Midnight Yellow", false, 0xFFF200, 0xFFF42E, 0xD1C600, 0xA9AFBA, 0xC0C6CF, 0x8F96A2, 0x14171C, 0x111419, 0x1A1D23, 0x1E2228, 0x22262D, 0x23272E, 0x2A2F37, 0x3A404A, 0x6D7581, 0x8A919C, 0xDDE1E7, 0xB0B6C0, 0xBFC5CE, 0xFF9E96, 0xD2483F, 0xF2F4F7, 0xFF8577, 0x7DB4E6, 0x7FD29A, 0xF2C46D },
        { "Violet Lime", false, 0x9BFF5A, 0xA9FF72, 0x7CCC48, 0xC9B0E8, 0xDBCBEF, 0xAB95C5, 0x18121C, 0x140A1C, 0x1F102B, 0x241332, 0x281538, 0x2B163C, 0x341D46, 0x452A5B, 0x7B5C93, 0x9680A8, 0xE1DEE3, 0xBBB4C0, 0xC8C2CC, 0xFFB08F, 0xD2483F, 0xF4F2F5, 0xFF8577, 0x7DB4E6, 0x7FD29A, 0xF2C46D },
        { "Crimson Night", false, 0xFF7E6E, 0xFF9183, 0xCC6458, 0xE8B4B4, 0xEFCECE, 0xC59999, 0x1D1112, 0x1D090B, 0x2D0D10, 0x351013, 0x3B1215, 0x3F1317, 0x4A1A1E, 0x5F262B, 0x98575D, 0xAB7D81, 0xE4DDDE, 0xC2B3B4, 0xCDC1C2, 0xFFD27A, 0xD2483F, 0xF5F2F3, 0xFF8577, 0x7DB4E6, 0x7FD29A, 0xF2C46D },
        { "Obsidian", false, 0xC9B6FF, 0xD1C0FF, 0xA091CC, 0xA9A6BC, 0xC6C4D3, 0x8F8DA0, 0x161519, 0x070609, 0x0B090E, 0x0C0B11, 0x0E0C12, 0x0F0D14, 0x121017, 0x18161F, 0x726C84, 0x908B9C, 0xE0DFE2, 0xB9B7BD, 0xC6C5C9, 0xFF9E96, 0xD2483F, 0xF3F3F4, 0xFF8577, 0x7DB4E6, 0x7FD29A, 0xF2C46D },
        { "Porcelain", true, 0xFF8FCB, 0xFF9FD2, 0xCC72A2, 0xD9C8F2, 0xE6DBF6, 0xB8AACE, 0x1A1320, 0xFBF9FD, 0xF1EAF8, 0xECE2F5, 0xE9DEF4, 0xF5F0FA, 0xFEFDFE, 0xCCB8E0, 0x8C70A9, 0x806699, 0x1F1A23, 0x503A64, 0x52455E, 0x9C1F16, 0xD2483F, 0x2E2735, 0xFF8577, 0x7DB4E6, 0x2E9E52, 0xC98A10 },
        { "Cobalt Flare", false, 0xFF8A70, 0xFF9B85, 0xCC6E59, 0xA9BFF5, 0xC6D5F8, 0x8FA2D0, 0x10131E, 0x080F24, 0x0D1737, 0x0F1B40, 0x111E47, 0x12204C, 0x192959, 0x263972, 0x4764BD, 0x7987AE, 0xDDDFE4, 0xB2B6C3, 0xC0C3CE, 0xFFD86E, 0xD2483F, 0xF2F3F5, 0xFF8577, 0x7DB4E6, 0x7FD29A, 0xF2C46D },
        { "Emerald Glow", false, 0x6CFF8E, 0x81FF9E, 0x56CC71, 0xD8D9A4, 0xE5E6C3, 0xB7B88B, 0x121C14, 0x0A1C0E, 0x102B16, 0x13321A, 0x15381C, 0x163C1E, 0x1D4626, 0x2A5B35, 0x5C9368, 0x80A889, 0xDEE3DF, 0xC1C8C2, 0xD2D6D2, 0xE2BFB8, 0xD2483F, 0xF2F5F3, 0xFF8577, 0x7DB4E6, 0x7FD29A, 0xF2C46D },
        { "Ember Gold", false, 0xFFCB45, 0xFFD260, 0xCCA237, 0xE3BE96, 0xECD4BA, 0xC1A17F, 0x1D1611, 0x1E1109, 0x2D1A0D, 0x351E0F, 0x3B2211, 0x3F2412, 0x4A2C19, 0x5F3C25, 0x997157, 0xAB8F7C, 0xE4E0DD, 0xC2B8B3, 0xCDC6C1, 0xFF9E96, 0xD2483F, 0xF5F3F2, 0xFF8577, 0x7DB4E6, 0x7FD29A, 0xF2C46D },
        { "Frostbite", false, 0x8FF3FF, 0x9FF4FF, 0x72C2CC, 0xD3E4EA, 0xE2EDF1, 0xB3C2C7, 0x0F1C1F, 0x06181B, 0x082429, 0x0A2B31, 0x0B3036, 0x0C333A, 0x113C43, 0x1B4D56, 0x50949F, 0x78A8B0, 0xDCE3E4, 0xB1C1C3, 0xBFCCCE, 0xFFA99E, 0xD2483F, 0xF2F5F5, 0xFF8577, 0x7DB4E6, 0x7FD29A, 0xF2C46D },
        { "Copper Tide", false, 0xFFA04D, 0xFFAE67, 0xCC803D, 0x8FD0BC, 0xB5E0D3, 0x79B1A0, 0x111D1A, 0x081E18, 0x0D2E25, 0x0F362B, 0x113C30, 0x124033, 0x194B3D, 0x256050, 0x569987, 0x7CAC9F, 0xDDE4E2, 0xC5CECC, 0xD7DBDA, 0xE4C9D3, 0xD2483F, 0xF2F5F4, 0xFF8577, 0x7DB4E6, 0x7FD29A, 0xF2C46D },
        { "Plum Gold", false, 0xFFD166, 0xFFD77C, 0xCCA751, 0xF0B0D4, 0xF5CBE2, 0xCC95B4, 0x1C1219, 0x200C19, 0x311227, 0x3A152D, 0x401832, 0x451936, 0x512241, 0x683055, 0x935C81, 0xA8809A, 0xE3DEE1, 0xC0B4BC, 0xCCC2C9, 0xFFA99E, 0xD2483F, 0xF5F2F4, 0xFF8577, 0x7DB4E6, 0x7FD29A, 0xF2C46D },
        { "Pebble Lemon", true, 0xFFE100, 0xFFE525, 0xCCB400, 0xF0ECDD, 0xF5F2E8, 0xCCC8BC, 0x141310, 0xD4CDB6, 0xD0C8AF, 0xCCC3A7, 0xC9C0A3, 0xC7BEA0, 0xDFDAC9, 0xA39462, 0x685E3D, 0x685E3D, 0x0D0C0A, 0x2E2A1E, 0x2E2A1E, 0x630606, 0xD2483F, 0x201E18, 0xFF8577, 0x7DB4E6, 0x2E9E52, 0xC98A10 },
        { "Graphite Tangerine", false, 0xFF7A00, 0xFF8D25, 0xCC6100, 0xC9C4BE, 0xDBD8D4, 0xABA6A1, 0x0C0B0B, 0x1E1C1A, 0x242220, 0x292624, 0x2E2A28, 0x332F2C, 0x3E3A36, 0x4F4944, 0x9D958E, 0x9D958E, 0xE9E8E7, 0xC9C5C2, 0xCFCDCB, 0xFFA9C9, 0xD2483F, 0xF5F5F5, 0xFF8577, 0x7DB4E6, 0x7FD29A, 0xF2C46D },
        { "Gunmetal Blue", false, 0x78A0FF, 0x8CAEFF, 0x6080CC, 0xBFC6F0, 0xD5D9F5, 0xA2A8CC, 0x0F101B, 0x292C47, 0x2F3353, 0x35395C, 0x393D63, 0x3D426B, 0x494F80, 0x5C63A0, 0x959AC2, 0x959AC2, 0xF8F8F8, 0xDEDEE3, 0xF7F7F8, 0xECDCCF, 0xD2483F, 0xF6F6F8, 0xFF8577, 0x7DB4E6, 0x7FD29A, 0xF2C46D },
        { "Slate Mint", false, 0xB4F5A8, 0xBFF6B4, 0x90C486, 0xBFD9CC, 0xD5E6DD, 0xA2B8AD, 0x0D1311, 0x273831, 0x2A3D36, 0x2F443D, 0x314740, 0x344B43, 0x3F5B50, 0x507467, 0x7EA597, 0x7EA597, 0xFDFDFD, 0xDEE2E0, 0xF9FAF9, 0xEEDFDB, 0xD2483F, 0xF6F8F7, 0xFF8577, 0x7DB4E6, 0x7FD29A, 0xF2C46D },
        { "Ink Azure", false, 0x3DB8FF, 0x59C2FF, 0x3093CC, 0x8FB8EE, 0xB5D0F3, 0x799CCA, 0x02060B, 0x070F1B, 0x091323, 0x0A1526, 0x0A1729, 0x0B192D, 0x0F213C, 0x163159, 0x5B8CD6, 0x5B8CD6, 0xDBE2EC, 0xA6BDE0, 0xA6BDE0, 0xFFA796, 0xD2483F, 0xF1F4F8, 0xFF8577, 0x7DB4E6, 0x7FD29A, 0xF2C46D },
        { "Chalk Apricot", true, 0xFF9F5C, 0xFFAD74, 0xCC7F49, 0xF2C6A8, 0xF6D9C6, 0xCEA88F, 0x181614, 0xFBF3EE, 0xF8E9E1, 0xF6E2D7, 0xF4DED2, 0xF3DBCD, 0xFCF7F4, 0xE6B294, 0xC1632D, 0xC5581A, 0x231913, 0x5D361F, 0x5D361F, 0x8C082A, 0xD2483F, 0x38271D, 0xFF8577, 0x7DB4E6, 0x2E9E52, 0xC98A10 },
        { "Concrete Green", true, 0x74F000, 0x88F225, 0x5CC000, 0xDDE8DA, 0xE8EFE6, 0xBCC5B9, 0x111310, 0xBACEB7, 0xB3C9B0, 0xADC5AA, 0xAAC3A7, 0xA8C1A4, 0xC6D6C3, 0x6E9868, 0x435D3F, 0x435D3F, 0x090B09, 0x1D261C, 0x1D261C, 0x5D0505, 0xD2483F, 0x151915, 0xFF8577, 0x7DB4E6, 0x2E9E52, 0xC98A10 },
        { "Steel Turquoise", false, 0x3FDCC8, 0x5BE1D0, 0x32B0A0, 0x9CC6E8, 0xBED9EF, 0x84A8C5, 0x081017, 0x193043, 0x1C374C, 0x203E56, 0x214059, 0x22425C, 0x295070, 0x35668F, 0x71A2CA, 0x71A2CA, 0xEDEEEF, 0xD1D8DD, 0xE9ECEF, 0xEAD2C8, 0xD2483F, 0xF5F7F9, 0xFF8577, 0x7DB4E6, 0x7FD29A, 0xF2C46D },
        { "Linen Meadow", true, 0x78DC4A, 0x8CE164, 0x60B03B, 0xB7CBF5, 0xD0DDF8, 0x9BACD0, 0x171715, 0xFAF9F2, 0xF5F3E9, 0xF1EEE1, 0xEEEBDC, 0xECE9D8, 0xDCE4F9, 0xB9B59F, 0x5F7FB0, 0x5F7FB0, 0x14161C, 0x2C3C62, 0x2C3C62, 0x93180E, 0xD2483F, 0x0A3FB8, 0xFF8577, 0x7DB4E6, 0x2E9E52, 0xC98A10 },
        { "Silver Lagoon", true, 0x58A8F8, 0x70B4F9, 0x4686C6, 0xA9C9EE, 0xC6DBF3, 0x8FABCA, 0x131517, 0xF5F8FC, 0xE1EBF5, 0xD5E3F1, 0xCCDDEE, 0xC4D8EB, 0xE9F0F8, 0x84ADD6, 0x3B76B1, 0x3B76B1, 0x10151A, 0x22384F, 0x22384F, 0x800D0D, 0xD2483F, 0x232F3B, 0xFF8577, 0x7DB4E6, 0x2E9E52, 0xC98A10 },
        };
        for (auto& p : v) p = ours (p);
        return v;
    }();
    return all;
}

const Making::Said& Making::said (int part)
{
    static constexpr Said all[] {
        { "window", "Window", "Behind Settings, the Explorer and what’s in them.", true },
        { "editors", "Files", "Behind what a file shows: a sound, a picture, a page.", true },
        { "menus", "Panels", "Behind panels, questions and messages.", true },
        { "lines", "Lines", "Lines between things, and a chosen row.", true },
        { "buttons", "Buttons", "A button that’s off.", true },
        { "highlight", "Highlight", "Whatever is on.", true },
        { "text", "Text", "Names and other main words.", true },
        { "quietText", "Second Text", "Labels, help and other small words.", true },
        { "warnings", "Warning Text", "Words that warn.", true },
        { "playhead", "Keyboard Ring", "The ring round what the keyboard has. In Kalibre: the playhead.", true },
        { "recording", "Warning Marks", "A mark that warns. In Kalibre: recording.", true },
        { "armAudio", "Audio Armed", "In Kalibre: a track ready to record audio.", false },
        { "armMidi", "MIDI Armed", "In Kalibre: a track ready to record MIDI.", false },
        { "meter", "Meters", "In Kalibre: a meter at a safe level.", false },
        { "loud", "Loud Meters", "In Kalibre: a meter close to its top.", false },
    };
    static_assert (std::size (all) == count);
    return all[std::clamp (part, 0, int (count) - 1)];
}

Palette made (const Making& m)
{
    const auto& c = m.colours;
    // Dark words or light ones, whichever read better on the window; and every ground then far enough from them.
    const bool light = contrast (black, c[Making::window]) >= contrast (white, c[Making::window]);
    const Rgb words = light ? black : white, far = light ? white : black;
    const auto behind = [&] (Rgb g) { for (int i = 0; i < 100 && contrast (words, g) < 8.0; ++i) g = mix (g, far, 0.04f); return g; };

    Palette p {};
    p.name = m.name;
    p.light = light;
    p.ground = behind (c[Making::window]);
    p.roll = behind (c[Making::editors]);
    p.sunken = behind (mix (p.roll, p.ground, 0.35f));
    p.lane = behind (mix (p.roll, p.ground, 0.6f));
    p.frameHover = mix (p.lane, p.ground, 0.5f);
    p.raised = behind (c[Making::menus]);
    p.rule = c[Making::lines];
    p.edge = p.scrollGrab = mix (p.ground, c[Making::words], 0.5f);
    p.control = c[Making::buttons];
    p.controlHover = mix (p.control, white, 0.35f);
    p.controlHeld = mix (p.control, black, 0.15f);
    p.accent = c[Making::highlight];
    p.ink = mix (p.ground, black, light ? 0.9f : 0.75f);
    p.text = c[Making::words];
    p.textDim = p.textOnRaised = c[Making::quietWords];
    p.warnText = c[Making::warnings];
    p.armAudio = 0xFF8577;
    p.armMidi = 0x7DB4E6;
    readable (p);
    p.focus = reach (reach (c[Making::line], p.roll, 4.6), p.ground, 4.6);
    p.warn = c[Making::recording];
    p.armAudio = c[Making::armAudio];
    p.armMidi = c[Making::armMidi];
    p.meterGreen = c[Making::meter];
    p.meterAmber = c[Making::loud];
    readable (p);
    for (int i = 0; i < 100 && contrast (p.text, p.rule) < 7.1; ++i) p.rule = mix (p.rule, far, 0.04f);
    return ours (p);
}

Making makingOf (const Palette& p)
{
    return { p.name, { p.ground, p.roll, p.raised, p.rule, p.control, p.accent, p.text, p.textDim, p.warnText, p.focus, p.warn, p.armAudio, p.armMidi, p.meterGreen, p.meterAmber } };
}

std::string hex (Rgb c)
{
    char s[8];
    std::snprintf (s, sizeof s, "#%06X", c & 0xFFFFFF);
    return s;
}

std::optional<Rgb> colour (std::string t)
{
    if (! t.empty() && t[0] == '#') t.erase (0, 1);
    if (t.size() == 3) t = { t[0], t[0], t[1], t[1], t[2], t[2] };
    if (t.size() != 6 || t.find_first_not_of ("0123456789abcdefABCDEF") != std::string::npos) return std::nullopt;
    return Rgb (std::stoul (t, nullptr, 16));
}

std::string text (const Making& m)
{
    std::string s = "Kalibre theme 1\nname " + m.name + "\n";
    for (int i = 0; i < Making::count; ++i) s += std::string (Making::said (i).key) + " " + hex (m.colours[size_t (i)]) + "\n";
    return s;
}

std::optional<Making> read (const std::string& words)
{
    std::istringstream in (words);
    std::string line;
    if (! std::getline (in, line) || line.rfind ("Kalibre theme", 0) != 0) return std::nullopt;
    Making m = makingOf (builtIn().front()); // a colour that's missing: the first theme's
    m.name.clear();
    while (std::getline (in, line))
    {
        const auto space = line.find (' ');
        if (space == std::string::npos) continue;
        const auto key = line.substr (0, space);
        auto rest = line.substr (space + 1);
        rest.erase (0, rest.find_first_not_of (" \t\r"));
        rest.erase (rest.find_last_not_of (" \t\r") + 1);
        if (key == "name") m.name = rest;
        for (int i = 0; i < Making::count; ++i)
            if (key == Making::said (i).key)
                if (const auto c = colour (rest)) m.colours[size_t (i)] = *c;
    }
    if (m.name.empty()) return std::nullopt;
    return m;
}
} // namespace themes
