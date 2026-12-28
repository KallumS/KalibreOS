// The look: the house colours in the chosen theme, the text size and fades.
//
// The colours are Good Idea's (its docs/COLOUR.md) and Kalibre's (its
// Theme.h); each theme's are in themes.cpp. Every window takes its colours
// from here and nowhere else. A theme of the musician's own is a file in
// Themes, beside look.json; while one is being made, only the window it's
// made in shows it.
#pragma once
#include <QColor>
#include <QFileSystemWatcher>
#include <QObject>
#include <QStringList>
#include "themes.h"

class Look : public QObject
{
    Q_OBJECT
    Q_PROPERTY (int theme READ theme WRITE setTheme NOTIFY changed)
    Q_PROPERTY (int size READ size WRITE setSize NOTIFY changed)
    Q_PROPERTY (bool fades READ fades WRITE setFades NOTIFY changed)
    Q_PROPERTY (QStringList names READ names NOTIFY changed)
    Q_PROPERTY (int builtIn READ builtIn CONSTANT)
    Q_PROPERTY (bool light READ light NOTIFY changed)
    Q_PROPERTY (bool making READ making NOTIFY makingChanged)
    Q_PROPERTY (bool made READ made NOTIFY makingChanged)
    Q_PROPERTY (QString makingName READ makingName WRITE setMakingName NOTIFY makingChanged)
    Q_PROPERTY (QVariantList parts READ parts NOTIFY makingChanged)
    Q_PROPERTY (QList<int> sizes READ sizes CONSTANT)
#define KOS_COLOUR(name) \
    Q_PROPERTY (QColor name READ name NOTIFY changed) \
public: \
    QColor name() const { return QColor (QRgb (0xff000000u | now().name)); }

    // On, and the controls it's the state of.
    KOS_COLOUR (accent)
    KOS_COLOUR (accentHover)
    KOS_COLOUR (accentHeld)
    KOS_COLOUR (control)
    KOS_COLOUR (controlHover)
    KOS_COLOUR (controlHeld)
    KOS_COLOUR (ink)
    // Grounds, darkest first.
    KOS_COLOUR (roll)
    KOS_COLOUR (sunken)
    KOS_COLOUR (bar)
    KOS_COLOUR (lane)
    KOS_COLOUR (frameHover)
    KOS_COLOUR (ground)
    KOS_COLOUR (raised)
    KOS_COLOUR (rule)
    KOS_COLOUR (scrollGrab)
    KOS_COLOUR (edge)
    // Words.
    KOS_COLOUR (text)
    KOS_COLOUR (textDim)
    KOS_COLOUR (textOnRaised)
    KOS_COLOUR (warnText)
    // Marks, never words.
    KOS_COLOUR (warn)
    KOS_COLOUR (focus)
    KOS_COLOUR (audio)
    KOS_COLOUR (midi)
#undef KOS_COLOUR

public:
    explicit Look (const QString& file, QObject* parent = nullptr);
    ~Look() override; // a theme still being made is kept
    int theme() const { return m_theme; }
    int size() const { return m_size; }
    bool fades() const { return m_fades; }
    QStringList names() const;
    QList<int> sizes() const { return { 100, 125, 150, 200 }; }
    void setTheme (int);
    void setSize (int);
    void setFades (bool);

    // Every fixed size goes through this, so the text size scales the lot.
    Q_INVOKABLE double px (double points) const { return points * m_size / 100.0; }
    // One of a theme's colours, by its name here, for choosing it by eye.
    Q_INVOKABLE QColor swatch (int theme, const QString& colour) const;
    int builtIn() const { return int (themes::builtIn().size()); } // the musician's own come after these
    bool light() const { return now().light; }

    // Making one, from the theme in use: a new one, or that one changed.
    bool making() const { return m_draft.has_value(); }
    bool made() const { return m_draft && *m_draft != m_opened; } // something to save
    QString makingName() const { return m_draft ? QString::fromStdString (m_draft->name) : QString(); }
    void setMakingName (const QString&);
    QVariantList parts() const; // what can be picked: { at, name, tip, colour, code }
    Q_INVOKABLE void newTheme();
    Q_INVOKABLE void editTheme();
    Q_INVOKABLE void pick (int part, const QColor&);
    Q_INVOKABLE bool pickCode (int part, const QString& typed); // "#30A0FF": false if it isn't one
    Q_INVOKABLE bool saveTheme();       // false: it couldn't be written
    Q_INVOKABLE void cancelTheme();
    Q_INVOKABLE bool deleteTheme();     // the one in use, when it's the musician's

    static double contrast (const QColor&, const QColor&);

signals:
    void changed();
    void makingChanged();

private:
    void read();
    void write();
    void readOwn();
    QString folder() const;
    QString fileFor (const std::string& name) const;
    std::string freeName (const std::string& wanted, const std::string& but) const;
    const themes::Palette& of (int theme) const;
    const themes::Palette& now() const { return m_drawn ? *m_drawn : of (m_theme); }
    std::vector<themes::Making> m_own;
    std::vector<themes::Palette> m_ownDrawn;
    std::optional<themes::Making> m_draft;
    std::optional<themes::Palette> m_drawn; // the draft, as it's drawn
    themes::Making m_opened;
    std::string m_editing; // the name it was saved under; empty: a new one
    QString m_file;
    QFileSystemWatcher m_watch;
    int m_theme = 0, m_size = 100;
    bool m_fades = true;
};
