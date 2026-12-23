// What the Explorer does to files. Each thing done is one step of Undo, as
// every gesture in Kalibre is, and nothing is ever written over or deleted:
// what's taken away goes in the Bin.
#pragma once
#include <QFileSystemWatcher>
#include <QObject>
#include <QUrl>
#include <QVariant>

class Files : public QObject
{
    Q_OBJECT
    Q_PROPERTY (QString home READ home CONSTANT)
    Q_PROPERTY (bool canUndo READ canUndo NOTIFY changed)
public:
    explicit Files (QObject* parent = nullptr);
    QString home() const;
    bool canUndo() const { return ! m_done.isEmpty(); }

    // Folders first, then files, by name: [{name, path, folder, size, changed}]
    Q_INVOKABLE QVariantList list (const QString& folder, bool hidden = false);
    Q_INVOKABLE QVariantList places() const;
    Q_INVOKABLE bool isFolder (const QString& path) const;
    Q_INVOKABLE QString parent (const QString& path) const;
    Q_INVOKABLE QUrl url (const QString& path) const { return QUrl::fromLocalFile (path); }
    // From a Home folder's name to its path, and the way there in steps.
    Q_INVOKABLE QVariantList steps (const QString& path) const;

    // Each says what happened, or what went wrong: {said, wrong}
    Q_INVOKABLE QVariantMap makeFolder (const QString& in);
    Q_INVOKABLE QVariantMap rename (const QString& path, const QString& name);
    Q_INVOKABLE QVariantMap move (const QStringList& paths, const QString& to);
    Q_INVOKABLE QVariantMap copy (const QStringList& paths, const QString& to);
    Q_INVOKABLE QVariantMap bin (const QStringList& paths);
    Q_INVOKABLE QVariantMap undo();

signals:
    void changed();

private:
    struct Move { QString from, to; };            // to put back: `to` to `from`
    struct Step { QString what; QList<Move> moved; QStringList made; };
    QVariantMap did (Step, const QString& said, const QString& wrong = {});
    QFileSystemWatcher m_watch;
    QList<Step> m_done;
};
