// The look: the house colours in the chosen theme, the text size and fades.
//
// The colours are Good Idea's (its docs/COLOUR.md) and Kalibre's (its
// Theme.h), and the themes are turned the way both turn them (gi_look.lua):
// a grey moves along the theme's own ramp by its lightness, the yellow
// becomes the theme's accent, any other colour keeps its hue. Every window
// takes its colours from here and nowhere else.
#pragma once
#include <QColor>
#include <QFileSystemWatcher>
#include <QObject>
#include <QStringList>

class Look : public QObject
{
    Q_OBJECT
    Q_PROPERTY (int theme READ theme WRITE setTheme NOTIFY changed)
    Q_PROPERTY (int size READ size WRITE setSize NOTIFY changed)
    Q_PROPERTY (bool fades READ fades WRITE setFades NOTIFY changed)
    Q_PROPERTY (QStringList names READ names CONSTANT)
    Q_PROPERTY (QList<int> sizes READ sizes CONSTANT)
#define KOS_COLOUR(name, hex) \
    Q_PROPERTY (QColor name READ name NOTIFY changed) \
public: \
    QColor name() const { return shown (0xff000000u | hex); }

    // On, and the controls it's the state of.
    KOS_COLOUR (accent, 0xFFF200)
    KOS_COLOUR (accentHover, 0xFFF42E)
    KOS_COLOUR (accentHeld, 0xD1C600)
    KOS_COLOUR (control, 0xA9AFBA)
    KOS_COLOUR (controlHover, 0xC0C6CF)
    KOS_COLOUR (controlHeld, 0x8F96A2)
    KOS_COLOUR (ink, 0x14171C)
    // Grounds, darkest first.
    KOS_COLOUR (roll, 0x111419)
    KOS_COLOUR (sunken, 0x1A1D23)
    KOS_COLOUR (bar, 0x1B1F25)
    KOS_COLOUR (lane, 0x1E2228)
    KOS_COLOUR (frameHover, 0x22262D)
    KOS_COLOUR (ground, 0x23272E)
    KOS_COLOUR (raised, 0x2A2F37)
    KOS_COLOUR (rule, 0x3A404A)
    KOS_COLOUR (scrollGrab, 0x6D7581)
    KOS_COLOUR (edge, 0x8A919C)
    // Words.
    KOS_COLOUR (text, 0xDDE1E7)
    KOS_COLOUR (textDim, 0xB0B6C0)
    KOS_COLOUR (textOnRaised, 0xBFC5CE)
    KOS_COLOUR (warnText, 0xFF9E96)
    // Marks, never words.
    KOS_COLOUR (warn, 0xD2483F)
    KOS_COLOUR (focus, 0xF2F4F7)
    KOS_COLOUR (audio, 0x6FA8DC)
    KOS_COLOUR (midi, 0x9DCB7A)
#undef KOS_COLOUR

public:
    explicit Look (const QString& file, QObject* parent = nullptr);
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
    // A theme's accent and ground, for choosing it by eye.
    Q_INVOKABLE QColor swatch (int theme, bool accent) const;

    // Turned, and a button moved off its ink until the words on it read at 7:1.
    QColor shown (unsigned house) const;
    static QColor turn (const QColor&, int theme);
    static double contrast (const QColor&, const QColor&);

signals:
    void changed();

private:
    void read();
    void write();
    QString m_file;
    QFileSystemWatcher m_watch;
    int m_theme = 0, m_size = 100;
    bool m_fades = true;
};
