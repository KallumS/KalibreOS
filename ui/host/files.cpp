#include "files.h"
#include <QCollator>
#include <QDateTime>
#include <QDir>
#include <QProcess>
#include <QStandardPaths>

static QString named (const QString& p) { return "“" + QFileInfo (p).fileName() + "”"; }
static QString many (const QStringList& p) { return p.size() == 1 ? named (p[0]) : QString::number (p.size()) + " items"; }

// "Song 2.wav" beside a "Song.wav" that's there: never written over.
static QString freeName (const QString& wanted)
{
    if (! QFileInfo::exists (wanted) && ! QFileInfo (wanted).isSymLink()) return wanted;
    const QFileInfo f (wanted);
    const QString end = f.isDir() || f.suffix().isEmpty() ? QString() : "." + f.suffix();
    const QString stem = end.isEmpty() ? f.fileName() : f.completeBaseName();
    for (int n = 2;; ++n)
        if (const auto p = QStringLiteral ("%1/%2 %3%4").arg (f.path(), stem).arg (n).arg (end); ! QFileInfo::exists (p)) return p;
}

Files::Files (QObject* parent) : QObject (parent)
{
    // The Bin is made in here, but only if this is there to make it in.
    QDir().mkpath (QStandardPaths::writableLocation (QStandardPaths::GenericDataLocation));
    connect (&m_watch, &QFileSystemWatcher::directoryChanged, this, &Files::changed);
}

QString Files::home() const { return QDir::homePath(); }
bool Files::isFolder (const QString& p) const { return QFileInfo (p).isDir(); }
QString Files::parent (const QString& p) const { return QFileInfo (p).path(); }

QVariantList Files::list (const QString& folder, bool hidden)
{
    if (const auto w = m_watch.directories(); ! w.isEmpty()) m_watch.removePaths (w);
    m_watch.addPath (folder);
    auto all = QDir (folder).entryInfoList (QDir::AllEntries | QDir::NoDotAndDotDot | (hidden ? QDir::Hidden : QDir::Filter (0)));
    // The plain "C" locale can't count.
    const QLocale here = QLocale().language() == QLocale::C ? QLocale (QLocale::English) : QLocale();
    QCollator by (here);
    by.setNumericMode (true); // Take 2 before Take 10
    by.setCaseSensitivity (Qt::CaseInsensitive);
    std::sort (all.begin(), all.end(), [&] (const QFileInfo& a, const QFileInfo& b) {
        return a.isDir() != b.isDir() ? a.isDir() : by.compare (a.fileName(), b.fileName()) < 0;
    });
    QVariantList out;
    for (const auto& f : all)
        out << QVariantMap { { "name", f.fileName() }, { "path", f.filePath() }, { "folder", f.isDir() }, { "size", f.size() }, { "changed", f.lastModified().toSecsSinceEpoch() } };
    return out;
}

QVariantList Files::places() const
{
    QVariantList out { QVariantMap { { "name", "Home" }, { "path", home() } } };
    for (const auto* n : { "Music", "Documents", "Pictures", "Videos", "Downloads", "Plug-ins" })
        if (const auto p = home() + "/" + n; isFolder (p)) out << QVariantMap { { "name", n }, { "path", p } };
    // Drives plugged in are here by themselves.
    for (const auto& d : QDir ("/run/media/" + qEnvironmentVariable ("USER")).entryInfoList (QDir::Dirs | QDir::NoDotAndDotDot))
        out << QVariantMap { { "name", d.fileName() }, { "path", d.filePath() }, { "drive", true } };
    return out;
}

QVariantList Files::steps (const QString& path) const
{
    QVariantList out;
    if (! path.startsWith ('/')) return out;   // a kind or a search isn't anywhere: climbing from it never ends
    QString p = path;
    while (true)
    {
        const bool top = p == home() || p == "/";
        out.prepend (QVariantMap { { "name", p == home() ? "Home" : p == "/" ? "Computer" : QFileInfo (p).fileName() }, { "path", p } });
        if (top) break;
        p = QFileInfo (p).path();
    }
    return out;
}

QVariantMap Files::did (Step s, const QString& said, const QString& wrong)
{
    if (! s.moved.isEmpty() || ! s.made.isEmpty()) m_done << s;
    if (m_done.size() > 100) m_done.removeFirst();
    emit changed();
    return { { "said", said }, { "wrong", wrong } };
}

QVariantMap Files::makeFolder (const QString& in)
{
    const auto p = freeName (in + "/New Folder");
    if (! QDir().mkpath (p)) return did ({}, {}, "A folder can’t be made here. Choose another place.");
    auto r = did ({ "New Folder", {}, { p } }, "Made " + named (p) + ".");
    r["path"] = p;
    return r;
}

QVariantMap Files::rename (const QString& path, const QString& name)
{
    if (name.trimmed().isEmpty() || name.contains ('/')) return did ({}, {}, "A name can’t be empty or have a / in it.");
    const auto to = QFileInfo (path).path() + "/" + name;
    if (to == path) return did ({}, {});
    if (QFileInfo::exists (to)) return did ({}, {}, "There’s already a " + named (to) + " here. Choose another name.");
    if (! QFile::rename (path, to)) return did ({}, {}, named (path) + " couldn’t be renamed. It may be in use, or not yours to change.");
    return did ({ "Rename", { { path, to } }, {} }, "Renamed to " + named (to) + ".");
}

QVariantMap Files::move (const QStringList& paths, const QString& to)
{
    Step s { "Move", {}, {} };
    QStringList not_;
    for (const auto& p : paths)
    {
        if (QFileInfo (p).path() == to || to == p || to.startsWith (p + "/")) continue;
        const auto t = freeName (to + "/" + QFileInfo (p).fileName());
        // A folder can't be renamed onto another drive; mv copies, then removes.
        const bool ok = QFile::rename (p, t) || QProcess::execute ("mv", { "--no-clobber", "--", p, t }) == 0;
        if (ok) s.moved << Move { p, t }; else not_ << p;
    }
    if (! not_.isEmpty()) return did (s, {}, many (not_) + " couldn’t be moved. The drive may be full, or not yours to change.");
    return did (s, s.moved.isEmpty() ? QString() : "Moved " + many (paths) + " to " + named (to) + ".");
}

QVariantMap Files::copy (const QStringList& paths, const QString& to)
{
    Step s { "Copy", {}, {} };
    for (const auto& p : paths)
    {
        const auto t = freeName (to + "/" + QFileInfo (p).fileName());
        if (QProcess::execute ("cp", { "--recursive", "--preserve=timestamps", "--reflink=auto", "--", p, t }) != 0)
        {
            if (QFileInfo::exists (t)) s.made << t;
            return did (s, {}, named (p) + " couldn’t be copied. The drive may be full.");
        }
        s.made << t;
    }
    return did (s, "Copied " + many (paths) + " to " + named (to) + ".");
}

QVariantMap Files::bin (const QStringList& paths)
{
    Step s { "Move to Bin", {}, {} };
    for (const auto& p : paths)
    {
        QString in;
        if (! QFile::moveToTrash (p, &in)) return did (s, {}, named (p) + " couldn’t go in the Bin, so it was left where it is.");
        s.moved << Move { p, in };
    }
    return did (s, "Moved " + many (paths) + " to the Bin.");
}

QVariantMap Files::undo()
{
    if (m_done.isEmpty()) return did ({}, {}, "There’s nothing to undo.");
    const auto s = m_done.takeLast();
    QStringList not_;
    for (auto m = s.moved.crbegin(); m != s.moved.crend(); ++m)
    {
        const auto back = freeName (m->from);
        if (! QFile::rename (m->to, back) && QProcess::execute ("mv", { "--no-clobber", "--", m->to, back }) != 0) not_ << m->from;
        // The Bin keeps a note beside each thing in it.
        if (m->to.contains ("/files/")) QFile::remove (QString (m->to).replace ("/files/", "/info/") + ".trashinfo");
    }
    for (const auto& p : s.made) // made by us, but maybe worked in since: to the Bin
        if (! QFile::moveToTrash (p)) not_ << p;
    emit changed();
    if (! not_.isEmpty()) return { { "said", "" }, { "wrong", many (not_) + " couldn’t be put back." } };
    return { { "said", "Undone: " + s.what + "." }, { "wrong", "" } };
}
