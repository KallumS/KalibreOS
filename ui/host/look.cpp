#include "look.h"
#include <QDir>
#include <QFile>
#include <QFileInfo>
#include <QJsonDocument>
#include <QJsonObject>
#include <QSaveFile>
#include <QVariantMap>
#include <algorithm>

using themes::Making;

namespace
{
constexpr auto ending = ".kalibretheme";
constexpr int mostOwn = 200;

// A name as a file's: what a drive won't take, left out.
QString fileName (const std::string& name)
{
    QString n;
    for (const QChar c : QString::fromStdString (name))
        if (c.isPrint() && ! QStringLiteral ("\"#@,;:<>*^|?\\/").contains (c)) n += c;
    n = n.trimmed().left (100);
    while (n.startsWith ('.')) n.remove (0, 1);
    return n;
}
bool same (const std::string& a, const std::string& b)
{
    return QString::fromStdString (a).compare (QString::fromStdString (b), Qt::CaseInsensitive) == 0 || fileName (a).compare (fileName (b), Qt::CaseInsensitive) == 0;
}
std::optional<Making> readFile (const QString& path)
{
    QFile f (path);
    if (f.size() > 65536 || ! f.open (QIODevice::ReadOnly)) return std::nullopt;
    return themes::read (f.readAll().toStdString());
}
} // namespace

double Look::contrast (const QColor& a, const QColor& b) { return themes::contrast (a.rgb() & 0xffffff, b.rgb() & 0xffffff); }

const themes::Palette& Look::of (int t) const
{
    const auto& k = themes::builtIn();
    if (t >= 0 && t < int (k.size())) return k[size_t (t)];
    t -= int (k.size());
    return t >= 0 && t < int (m_ownDrawn.size()) ? m_ownDrawn[size_t (t)] : k.front();
}

QStringList Look::names() const
{
    QStringList n;
    for (const auto& p : themes::builtIn()) n << QString::fromStdString (p.name);
    for (const auto& m : m_own) n << QString::fromStdString (m.name);
    return n;
}

QColor Look::swatch (int theme, const QString& colour) const
{
    const auto& p = of (theme);
    const std::pair<const char*, themes::Rgb> all[] { { "ground", p.ground }, { "sunken", p.sunken }, { "raised", p.raised }, { "rule", p.rule }, { "edge", p.edge },
                                                      { "control", p.control }, { "accent", p.accent }, { "text", p.text }, { "textDim", p.textDim } };
    for (const auto& [name, c] : all) if (colour == QLatin1String (name)) return QColor (QRgb (0xff000000u | c));
    return {};
}

// Every window is a program of its own, so the choice is in a file they all
// watch: change it in Settings and the bar follows.
Look::Look (const QString& file, QObject* parent) : QObject (parent), m_file (file)
{
    QDir().mkpath (QFileInfo (file).path());
    readOwn();
    read();
    m_watch.addPath (QFileInfo (file).path());
    connect (&m_watch, &QFileSystemWatcher::directoryChanged, this, [this] { read(); });
}

Look::~Look() { if (made()) saveTheme(); }

QString Look::folder() const { return QFileInfo (m_file).path() + "/Themes"; }
QString Look::fileFor (const std::string& name) const { return folder() + "/" + fileName (name) + ending; }

// The musician's own, by name. One that can't be read is left out; one copied
// in by hand under a name that's taken goes by its file's.
void Look::readOwn()
{
    std::vector<Making> own;
    const auto taken = [&own] (const std::string& n) {
        return std::any_of (themes::builtIn().begin(), themes::builtIn().end(), [&n] (const auto& p) { return same (p.name, n); })
               || std::any_of (own.begin(), own.end(), [&n] (const auto& m) { return same (m.name, n); });
    };
    for (const auto& f : QDir (folder()).entryInfoList ({ QString ("*") + ending }, QDir::Files, QDir::Name))
        if (auto m = readFile (f.filePath()))
        {
            if (taken (m->name)) m->name = f.completeBaseName().toStdString();
            if (! taken (m->name) && int (own.size()) < mostOwn) own.push_back (*m);
        }
    std::sort (own.begin(), own.end(), [] (const Making& a, const Making& b) { return QString::fromStdString (a.name).compare (QString::fromStdString (b.name), Qt::CaseInsensitive) < 0; });
    if (own == m_own) return;
    m_own = std::move (own);
    m_ownDrawn.clear();
    for (const auto& m : m_own) m_ownDrawn.push_back (themes::made (m));
}

void Look::read()
{
    QFile f (m_file);
    if (! f.open (QIODevice::ReadOnly)) return;
    const auto o = QJsonDocument::fromJson (f.readAll()).object();
    const auto was = m_own;
    readOwn();
    // By its name, so a list that changes can't turn one into another. Before
    // names were kept there were eleven, in the places they still have.
    int theme = int (names().indexOf (o["name"].toString()));
    if (theme < 0) theme = o.contains ("name") ? 0 : std::clamp (o["theme"].toInt(), 0, 10);
    const int size = sizes().contains (o["size"].toInt()) ? o["size"].toInt() : 100;
    const bool fades = o["fades"].toBool (true);
    if (theme == m_theme && size == m_size && fades == m_fades && was == m_own) return;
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
        // "light" is for the apps, which are told whether the desk is dark (kos-apps).
        f.write (QJsonDocument (QJsonObject { { "theme", m_theme }, { "name", QString::fromStdString (of (m_theme).name) }, { "light", of (m_theme).light },
                                              { "size", m_size }, { "fades", m_fades } }).toJson());
        f.commit();
    }
    emit changed();
}

void Look::setTheme (int t)
{
    if (m_draft) cancelTheme();
    t = std::clamp (t, 0, int (names().size()) - 1);
    if (t != m_theme) { m_theme = t; write(); }
}
void Look::setSize (int s) { if (s != m_size && sizes().contains (s)) { m_size = s; write(); } }
void Look::setFades (bool f) { if (f != m_fades) { m_fades = f; write(); } }

// ---- Making one ----
std::string Look::freeName (const std::string& wanted, const std::string& but) const
{
    const auto base = fileName (wanted).isEmpty() ? std::string ("My Theme") : wanted;
    const auto taken = [&] (const std::string& n) {
        for (const auto& p : themes::builtIn()) if (same (p.name, n)) return true;
        for (const auto& m : m_own) if (m.name != but && same (m.name, n)) return true;
        return false;
    };
    auto n = base;
    for (int i = 2; taken (n); ++i) n = base + " " + std::to_string (i);
    return n;
}

void Look::newTheme()
{
    if (m_draft || int (m_own.size()) >= mostOwn) return;
    const int own = m_theme - builtIn();
    m_draft = own >= 0 ? m_own[size_t (own)] : themes::makingOf (of (m_theme));
    m_draft->name = freeName ("My Theme", {});
    m_opened = *m_draft;
    m_editing.clear();
    m_drawn = themes::made (*m_draft);
    emit changed();
    emit makingChanged();
}

void Look::editTheme()
{
    const int own = m_theme - builtIn();
    if (m_draft || own < 0 || own >= int (m_own.size())) return;
    m_draft = m_opened = m_own[size_t (own)];
    m_editing = m_draft->name;
    m_drawn = themes::made (*m_draft);
    emit changed();
    emit makingChanged();
}

void Look::setMakingName (const QString& n)
{
    if (! m_draft || n.trimmed().isEmpty() || n.trimmed() == makingName()) return;
    m_draft->name = n.simplified().left (40).toStdString();
    emit makingChanged();
}

QVariantList Look::parts() const
{
    QVariantList all;
    if (m_draft)
        for (int i = 0; i < Making::count; ++i)
            if (const auto& s = Making::said (i); s.here)
                all << QVariantMap { { "at", i }, { "name", QString::fromUtf8 (s.name) }, { "tip", QString::fromUtf8 (s.tip) },
                                     { "colour", QColor (QRgb (0xff000000u | m_draft->colours[size_t (i)])) }, { "code", QString::fromStdString (themes::hex (m_draft->colours[size_t (i)])) } };
    return all;
}

void Look::pick (int part, const QColor& c)
{
    if (! m_draft || part < 0 || part >= Making::count || ! c.isValid()) return;
    auto& at = m_draft->colours[size_t (part)];
    if (at == (c.rgb() & 0xffffff)) return;
    at = c.rgb() & 0xffffff;
    m_drawn = themes::made (*m_draft);
    emit changed();
    emit makingChanged();
}

bool Look::pickCode (int part, const QString& typed)
{
    const auto c = themes::colour (typed.trimmed().toStdString());
    if (c) pick (part, QColor (QRgb (0xff000000u | *c)));
    return c.has_value();
}

bool Look::saveTheme()
{
    if (! m_draft) return true;
    auto m = *m_draft;
    m.name = freeName (m.name, m_editing);
    QDir().mkpath (folder());
    QSaveFile f (fileFor (m.name));
    const auto words = QByteArray::fromStdString (themes::text (m));
    if (! f.open (QIODevice::WriteOnly) || f.write (words) != words.size() || ! f.commit()) return false;
    if (! m_editing.empty() && fileFor (m_editing) != fileFor (m.name)) QFile::remove (fileFor (m_editing));
    m_draft.reset();
    m_drawn.reset();
    readOwn();
    m_theme = std::max (0, int (names().indexOf (QString::fromStdString (m.name))));
    write(); // the other windows look when this changes
    emit makingChanged();
    return true;
}

void Look::cancelTheme()
{
    if (! m_draft) return;
    m_draft.reset();
    m_drawn.reset();
    emit changed();
    emit makingChanged();
}

bool Look::deleteTheme()
{
    const int own = m_theme - builtIn();
    if (m_draft || own < 0 || own >= int (m_own.size())) return false;
    const auto name = m_own[size_t (own)].name;
    auto path = fileFor (name);
    // One given another name by hand: whichever file says it's this one.
    if (const auto m = readFile (path); ! m || m->name != name)
        for (const auto& f : QDir (folder()).entryInfoList ({ QString ("*") + ending }, QDir::Files))
            if (const auto it = readFile (f.filePath()); it && (it->name == name || f.completeBaseName().toStdString() == name)) { path = f.filePath(); break; }
    if (! QFile::remove (path)) return false;
    m_theme = 0;
    readOwn();
    write();
    return true;
}
