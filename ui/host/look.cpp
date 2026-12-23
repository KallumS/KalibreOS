#include "look.h"
#include <QDir>
#include <QFile>
#include <QFileInfo>
#include <QJsonDocument>
#include <QJsonObject>
#include <QSaveFile>
#include <algorithm>
#include <array>
#include <cmath>

namespace
{
// Straight from gi_look.lua: the house greys' brightness, black to white, and
// each theme's grey at each, its accent first.
constexpr std::array<double, 12> steps { 0.000000, 0.006897, 0.012197, 0.015733, 0.020056, 0.050607,
                                         0.175588, 0.280544, 0.464918, 0.749921, 0.902940, 1.000000 };
struct Theme
{
    const char* name;
    unsigned accent;
    bool light;
    std::array<unsigned, 12> greys;
};
const std::array<Theme, 10> themes { {
    { "Violet Lime", 0x9BFF5A, false, { 0x000000, 0x150D19, 0x201427, 0x25172D, 0x2C1C36, 0x463153, 0x7C658B, 0x9786A2, 0xBBB6BF, 0xE1DEE2, 0xF4F3F4, 0xFFFFFF } },
    { "Crimson Night", 0xFF7E6E, false, { 0x000000, 0x1B0B0C, 0x291213, 0x301516, 0x39181A, 0x582D30, 0x906063, 0xA58385, 0xC0B5B5, 0xE3DEDE, 0xF4F3F3, 0xFFFFFF } },
    { "Obsidian", 0xC9B6FF, false, { 0x000000, 0x080809, 0x0D0C0E, 0x0F0E11, 0x111114, 0x1D1C20, 0x75737D, 0x929097, 0xB9B9BB, 0xE0E0E1, 0xF3F3F4, 0xFFFFFF } },
    { "Porcelain", 0x7CC6FF, true, { 0xFFFFFF, 0xFBFBFC, 0xF0F1F2, 0xEAEBEE, 0xE6E7EA, 0xC8CBD0, 0x7E8590, 0x7A7E85, 0x434B56, 0x1E1E20, 0x0C0C0C, 0x000000 } },
    { "Cobalt Flare", 0xFF8A70, false, { 0x000000, 0x0B101B, 0x11182A, 0x141C31, 0x18213A, 0x2C3859, 0x5F6D91, 0x828CA6, 0xB4B8C0, 0xDEDFE3, 0xF3F3F4, 0xFFFFFF } },
    { "Emerald Glow", 0x6CFF8E, false, { 0x000000, 0x0D1910, 0x142719, 0x172D1E, 0x1C3623, 0x31533B, 0x658B6F, 0x86A28E, 0xBDC3BE, 0xDEE2E0, 0xF3F4F3, 0xFFFFFF } },
    { "Ember Gold", 0xFFCB45, false, { 0x000000, 0x1A0F0D, 0x271713, 0x2E1B17, 0x37201B, 0x543730, 0x8C6B63, 0xA28B85, 0xBFB7B5, 0xE2DFDE, 0xF4F3F3, 0xFFFFFF } },
    { "Frostbite", 0x8FF3FF, false, { 0x000000, 0x0D161A, 0x132127, 0x17272E, 0x1B2E37, 0x304A54, 0x63808C, 0x859AA2, 0xB5BCBF, 0xDEE1E2, 0xF3F4F4, 0xFFFFFF } },
    { "Copper Tide", 0xFFA04D, false, { 0x000000, 0x0C1A18, 0x122824, 0x15302B, 0x193833, 0x2E564F, 0x618F86, 0x84A49E, 0xBEC5C4, 0xDEE3E2, 0xF3F4F4, 0xFFFFFF } },
    { "Plum Gold", 0xFFD166, false, { 0x000000, 0x180F16, 0x241622, 0x2B1A28, 0x331F2F, 0x4F364B, 0x866982, 0x9E8A9B, 0xBDB7BC, 0xE2DFE1, 0xF4F3F4, 0xFFFFFF } },
} };

struct Rgb { double r, g, b; };
Rgb parts (unsigned c) { return { (c >> 16 & 255) / 255.0, (c >> 8 & 255) / 255.0, (c & 255) / 255.0 }; }
double limit (double v) { return std::clamp (v, 0.0, 1.0); }
double lin (double v) { return v <= 0.04045 ? v / 12.92 : std::pow ((v + 0.055) / 1.055, 2.4); }
double lum (Rgb c) { return 0.2126 * lin (c.r) + 0.7152 * lin (c.g) + 0.0722 * lin (c.b); }

std::pair<double, double> hue (Rgb c)
{
    const double mx = std::max ({ c.r, c.g, c.b }), mn = std::min ({ c.r, c.g, c.b });
    if (mx == mn) return { 0, 0 };
    const double d = mx - mn;
    const double h = mx == c.r ? (c.g - c.b) / d + (c.g < c.b ? 6 : 0) : mx == c.g ? (c.b - c.r) / d + 2 : (c.r - c.g) / d + 4;
    return { h, d / std::max (0.000001, 1 - std::abs (mx + mn - 1)) };
}
} // namespace

QColor Look::turn (const QColor& col, int theme)
{
    if (theme <= 0 || theme > int (themes.size())) return col;
    const Theme& t = themes[size_t (theme - 1)];
    const Rgb in { col.redF(), col.greenF(), col.blueF() };
    const double y = lum (in);
    size_t i = 0;
    while (i < 10 && y >= steps[i + 1]) ++i;
    double k = std::min (1.0, (y - steps[i]) / (steps[i + 1] - steps[i]));
    const Rgb lo = parts (t.greys[i]), hi = parts (t.greys[i + 1]);
    const Rgb grey { lo.r + (hi.r - lo.r) * k, lo.g + (hi.g - lo.g) * k, lo.b + (hi.b - lo.b) * k };
    const auto out = [&] (Rgb c) { return QColor::fromRgb (int (std::floor (limit (c.r) * 255 + 0.5)), int (std::floor (limit (c.g) * 255 + 0.5)), int (std::floor (limit (c.b) * 255 + 0.5)), col.alpha()); };
    const double chroma = std::max ({ in.r, in.g, in.b }) - std::min ({ in.r, in.g, in.b });
    if (chroma <= 0.05) return out (grey);

    double want = lum (lo) * (1 - k) + lum (hi) * k;
    auto [h, s] = hue (in);
    double d = std::abs (h - 0.949020);
    if (d > 3) d = 6 - d;
    if (d < 0.48 && s >= 0.3) // the house yellow: the theme's accent
    {
        const Rgb a = parts (t.accent);
        const auto [ah, as] = hue (a);
        h = ah;
        s *= as;
        want = t.light ? std::max (want, 0.13) : std::min (want, lum (a));
    }
    const double cr = limit (std::abs (h - 3) - 1) - 0.5, cg = limit (2 - std::abs (h - 2)) - 0.5, cb = limit (2 - std::abs (h - 4)) - 0.5;
    double low = 0, high = 1, m = 0, c = 0;
    for (int n = 0; n < 14; ++n)
    {
        m = (low + high) * 0.5;
        c = (1 - std::abs (2 * m - 1)) * s;
        (lum ({ limit (m + c * cr), limit (m + c * cg), limit (m + c * cb) }) < want ? low : high) = m;
    }
    k = std::min (1.0, (chroma - 0.05) / 0.1);
    return out ({ grey.r + (m + c * cr - grey.r) * k, grey.g + (m + c * cg - grey.g) * k, grey.b + (m + c * cb - grey.b) * k });
}

QColor Look::shown (unsigned house) const
{
    QColor c = turn (QColor (QRgb (house)), m_theme);
    const bool button = house == 0xffA9AFBA || house == 0xffC0C6CF || house == 0xff8F96A2 || house == 0xffFFF200 || house == 0xffFFF42E || house == 0xffD1C600;
    if (! button) return c;
    const QColor ink = turn (QColor (QRgb (0xff14171C)), m_theme);
    const bool inkIsDark = ink.lightnessF() < 0.5;
    for (int n = 0; n < 100 && contrast (c, ink) < (house == 0xff8F96A2 || house == 0xffD1C600 ? 4.5 : 7.0); ++n)
        c = QColor::fromHslF (std::max (0.0f, c.hslHueF()), c.hslSaturationF(), std::clamp (c.lightnessF() + (inkIsDark ? 0.01f : -0.01f), 0.0f, 1.0f));
    return c;
}

double Look::contrast (const QColor& a, const QColor& b)
{
    const double x = lum ({ a.redF(), a.greenF(), a.blueF() }), y = lum ({ b.redF(), b.greenF(), b.blueF() });
    return (std::max (x, y) + 0.05) / (std::min (x, y) + 0.05);
}

QStringList Look::names() const
{
    QStringList n { "Midnight Yellow" };
    for (const auto& t : themes) n << t.name;
    return n;
}

QColor Look::swatch (int theme, bool accent) const
{
    return turn (QColor (QRgb (accent ? 0xffFFF200 : 0xff23272E)), theme);
}

// Every window is a program of its own, so the choice is in a file they all
// watch: change it in Settings and the bar follows.
Look::Look (const QString& file, QObject* parent) : QObject (parent), m_file (file)
{
    QDir().mkpath (QFileInfo (file).path());
    read();
    m_watch.addPath (QFileInfo (file).path());
    connect (&m_watch, &QFileSystemWatcher::directoryChanged, this, [this] { read(); });
}

void Look::read()
{
    QFile f (m_file);
    if (! f.open (QIODevice::ReadOnly)) return;
    const auto o = QJsonDocument::fromJson (f.readAll()).object();
    const int theme = std::clamp (o["theme"].toInt(), 0, int (themes.size()));
    const int size = sizes().contains (o["size"].toInt()) ? o["size"].toInt() : 100;
    const bool fades = o["fades"].toBool (true);
    if (theme == m_theme && size == m_size && fades == m_fades) return;
    m_theme = theme;
    m_size = size;
    m_fades = fades;
    emit changed();
}

void Look::write()
{
    QSaveFile f (m_file);
    if (f.open (QIODevice::WriteOnly))
    {
        f.write (QJsonDocument (QJsonObject { { "theme", m_theme }, { "size", m_size }, { "fades", m_fades } }).toJson());
        f.commit();
    }
    emit changed();
}

void Look::setTheme (int t) { if (t != m_theme) { m_theme = std::clamp (t, 0, int (themes.size())); write(); } }
void Look::setSize (int s) { if (s != m_size && sizes().contains (s)) { m_size = s; write(); } }
void Look::setFades (bool f) { if (f != m_fades) { m_fades = f; write(); } }
