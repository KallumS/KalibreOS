#include "bus.h"
#include "files.h"
#include "look.h"
#include <QDir>
#include <QGuiApplication>
#include <QJsonDocument>
#include <QQmlComponent>
#include <QQmlEngine>
#include <QQuickItem>
#include <QQuickWindow>
#include <QRegularExpression>
#include <QSignalSpy>
#include <QTemporaryDir>
#include <QtTest>
#include <functional>

class NoDesk : public QObject // what the pages ask of the desk (main.cpp), without one
{
    Q_OBJECT
    Q_PROPERTY (bool rendering MEMBER m_rendering CONSTANT)
    Q_PROPERTY (QVariant show MEMBER m_show CONSTANT)
public:
    bool m_rendering = false;
    QVariant m_show;
};

class UiTest : public QObject
{
    Q_OBJECT
private slots:
    void initTestCase()
    {
        qputenv ("HOME", m_home.path().toUtf8());
        qputenv ("XDG_DATA_HOME", (m_home.path() + "/.local/share").toUtf8());
        QDir (m_home.path()).mkpath ("Music/Old");
        m_look = new Look (m_home.path() + "/page/look.json", this);
        qmlRegisterSingletonInstance ("Kalibre", 1, 0, "Look", m_look);
        qmlRegisterSingletonInstance ("Kalibre", 1, 0, "Desk", &m_desk);
    }

    // The rule the family keeps: every word 7:1 on what it sits on, in every
    // theme, whatever colours one of the musician's own is made of.
    void wordsReadInEveryTheme()
    {
        using themes::Rgb;
        const auto reads = [] (const themes::Palette& p) {
            const auto ok = [&p] (Rgb words, Rgb on, double least, const char* what) {
                const double c = themes::contrast (words, on);
                if (c < least) qWarning ("%s: %s is %.2f:1", p.name.c_str(), what, c);
                return c >= least;
            };
            bool good = true;
            for (const Rgb on : { p.ground, p.sunken, p.bar, p.roll })
                good = ok (p.text, on, 7, "text") && ok (p.textDim, on, 7, "dim text") && ok (p.warnText, on, 7, "a warning") && ok (p.edge, on, 3, "an edge")
                       && ok (p.audio, on, 3, "sound's mark") && ok (p.midi, on, 3, "MIDI's mark") && good;
            good = ok (p.text, p.raised, 7, "text on menus") && ok (p.textOnRaised, p.raised, 7, "dim text on menus") && ok (p.text, p.rule, 7, "a chosen row") && good;
            for (const Rgb on : { p.accent, p.accentHover, p.control, p.controlHover }) good = ok (p.ink, on, 7, "ink on a button") && good;
            return good;
        };
        QCOMPARE (themes::builtIn().size(), size_t (20));
        for (const auto& p : themes::builtIn()) QVERIFY (reads (p));
        unsigned seed = 12345;
        const auto next = [&seed] { seed = seed * 1664525u + 1013904223u; return seed >> 8; };
        for (int i = 0; i < 2000; ++i)
        {
            themes::Making m;
            m.name = "Random " + std::to_string (i);
            for (auto& c : m.colours) c = i % 4 == 1 ? 0x010101 * (next() & 255) : next();
            if (i < 3) m.colours.fill (i == 0 ? 0x000000 : i == 1 ? 0xFFFFFF : 0x777777);
            QVERIFY (reads (themes::made (m)));
        }

        // The first is the house's own: these very colours, its greys leaning blue.
        Look l (m_home.path() + "/look.json");
        QCOMPARE (l.accent(), QColor ("#FFF200"));
        QCOMPARE (l.bar(), QColor ("#1B1F25"));
        QCOMPARE (l.audio(), QColor ("#6FA8DC"));
        for (const auto& g : { l.ground(), l.control(), l.text(), l.rule() }) QVERIFY (g.red() < g.green() && g.green() < g.blue());
        for (int t = 0; t < l.builtIn(); ++t) { l.setTheme (t); QCOMPARE (l.accent(), l.swatch (t, "accent")); }
    }

    void theLookIsKept()
    {
        const auto f = m_home.path() + "/kept.json";
        Look a (f), b (f);
        a.setTheme (3);
        a.setSize (150);
        a.setSize (117); // not one of the sizes
        QTRY_COMPARE (b.theme(), 3); // another window follows
        QCOMPARE (Look (f).size(), 150);
        QCOMPARE (a.px (20), 30.0);
        // Kept by its name; and from before names were, by its place.
        const auto put = [&f] (const char* json) { QFile x (f); QVERIFY (x.open (QIODevice::WriteOnly)); x.write (json); };
        put ("{\"theme\": 4, \"size\": 100}");
        QCOMPARE (Look (f).names()[Look (f).theme()], QString ("Silver Lagoon"));
        put ("{\"theme\": 2, \"name\": \"Slate Mint\"}");
        QCOMPARE (Look (f).names()[Look (f).theme()], QString ("Slate Mint"));
        put ("{\"theme\": 14, \"name\": \"Since Deleted\"}"); // no raw strings here: moc skips a class with one that has brackets in
        QCOMPARE (Look (f).theme(), 0);
        // The apps are told whether it's light (kos-apps reads this).
        Look c (f);
        c.setTheme (int (c.names().indexOf ("Linen Meadow")));
        QFile x (f);
        QVERIFY (x.open (QIODevice::ReadOnly));
        QVERIFY (QJsonDocument::fromJson (x.readAll())["light"].toBool());
    }

    void aThemeOfOnesOwn()
    {
        const auto f = m_home.path() + "/own/look.json";
        const auto files = [&] { return QDir (m_home.path() + "/own/Themes").entryList (QDir::Files); };
        Look a (f), b (f);
        a.setTheme (14);
        QTRY_COMPARE (b.theme(), 14);
        a.newTheme();
        QVERIFY (a.making() && ! a.made());
        QCOMPARE (a.ground(), b.ground());
        QCOMPARE (a.parts().size(), 11);
        a.pick (themes::Making::window, QColor ("#204060"));
        QVERIFY (a.made());
        QCOMPARE (a.ground(), QColor ("#204060"));
        QVERIFY (a.pickCode (themes::Making::highlight, "ff50c0"));
        QVERIFY (! a.pickCode (themes::Making::highlight, "pink"));
        QCOMPARE (a.accent(), QColor ("#FF50C0"));
        QTest::qWait (100);
        QVERIFY (b.ground() != a.ground()); // the others wait until it's saved
        a.setMakingName ("Slate Mint");      // taken: the next free
        QVERIFY (a.saveTheme());
        QCOMPARE (a.names().last(), QString ("Slate Mint 2"));
        QTRY_COMPARE (b.ground(), QColor ("#204060"));
        QCOMPARE (Look (f).theme(), 20);

        // Changed and named again: one file still. Cancelled: as it was.
        a.editTheme();
        a.setMakingName ("Caf\u00e9: A/B");
        a.pick (themes::Making::window, QColor ("#602040"));
        QVERIFY (a.saveTheme());
        QCOMPARE (files().size(), 1);
        QTRY_COMPARE (b.names().last(), QString ("Caf\u00e9: A/B"));
        a.editTheme();
        a.pick (themes::Making::window, QColor ("#103010"));
        a.cancelTheme();
        QCOMPARE (a.ground(), QColor ("#602040"));

        // A file from Kalibre is a theme here; one that's broken is left out.
        const auto put = [&] (const char* name, const char* words) { QFile x (m_home.path() + "/own/Themes/" + name); QVERIFY (x.open (QIODevice::WriteOnly)); x.write (words); };
        put ("Broken.kalibretheme", "not one");
        put ("Deep.kalibretheme", "Kalibre theme 1\nname Deep\nwindow #102030\nhighlight #30FFD0\nlater #ffffff\n");
        put ("Copy.kalibretheme", "Kalibre theme 1\nname Obsidian\nwindow #102030\n");
        QCOMPARE (Look (f).names().mid (20), QStringList ({ "Caf\u00e9: A/B", "Copy", "Deep" }));
        QCOMPARE (Look (f).names()[Look (f).theme()], QString ("Caf\u00e9: A/B"));

        // Deleted: gone, and the first theme used. Kalibre's own can't be.
        QVERIFY (a.deleteTheme());
        QCOMPARE (a.theme(), 0);
        QVERIFY (! a.deleteTheme());
        QCOMPARE (files().size(), 3);

        // Settings closed in the middle keeps what was made.
        { Look c (f); c.newTheme(); c.pick (themes::Making::window, QColor ("#304050")); }
        QCOMPARE (Look (f).ground(), QColor ("#304050"));
        { Look c (f); c.newTheme(); } // nothing picked: nothing kept
        QCOMPARE (Look (f).names().size(), 23);

        // Nowhere to put it: said, never thought kept.
        const auto g = m_home.path() + "/full/look.json";
        Look d (g);
        QFile inTheWay (m_home.path() + "/full/Themes");
        QVERIFY (inTheWay.open (QIODevice::WriteOnly));
        d.newTheme();
        d.pick (themes::Making::window, QColor ("#304050"));
        QVERIFY (! d.saveTheme());
        QVERIFY (d.making());
        d.cancelTheme();
    }

    // The page itself: every theme there, one chosen by a press, and one made on the picker.
    void theAppearancePage()
    {
        QTest::failOnWarning (QRegularExpression ("\\.qml"));
        QQmlEngine e;
        for (const auto* at : { KOS_QT "/qt-6/qml", KOS_QT "/qml", KOS_QT "/../qml" }) e.addImportPath (at);
        QQmlComponent c (&e, QUrl::fromLocalFile (KOS_QML "/pages/Appearance.qml"));
        QScopedPointer<QObject> made (c.create());
        QVERIFY2 (made, qPrintable (c.errorString()));
        auto* page = qobject_cast<QQuickItem*> (made.data());
        QQuickWindow w;
        w.resize (660, 1400);
        page->setParentItem (w.contentItem());
        page->setWidth (660);
        w.show();
        QVERIFY (QTest::qWaitForWindowExposed (&w));
        const std::function<QQuickItem*(QQuickItem*, const QByteArray&, const QString&)> named = [&named] (QQuickItem* in, const QByteArray& property, const QString& is) -> QQuickItem* {
            if (in->isVisible() && in->property (property).toString() == is) return in;
            for (auto* k : in->childItems()) if (auto* found = named (k, property, is)) return found;
            return nullptr;
        };
        const auto press = [&w] (QQuickItem* i, QPointF at) { QTest::mouseClick (&w, Qt::LeftButton, {}, i->mapToScene (at).toPoint()); };
        m_look->setTheme (0);
        auto* card = named (page, "place", "19");
        QVERIFY (card);
        press (card, { 30, 30 });
        QTRY_COMPARE (m_look->theme(), 19);
        QTest::qWait (600); // not the second press of a double one
        auto* start = named (page, "label", QStringLiteral ("New Theme…"));
        QVERIFY (start);
        press (start, { 20, 14 });
        QTRY_VERIFY (m_look->making());
        QTest::qWait (100);
        const std::function<QQuickItem*(QQuickItem*)> picker = [&picker] (QQuickItem* in) -> QQuickItem* {
            if (in->isVisible() && in->property ("strong").isValid()) return in;
            for (auto* k : in->childItems()) if (auto* found = picker (k)) return found;
            return nullptr;
        };
        auto* hue = picker (page);
        QVERIFY (hue);
        QVERIFY (hue->width() > 300 && hue->height() > 150);
        const auto before = m_look->ground();
        press (hue, { hue->width() * 0.8, hue->height() * 0.4 });
        QTRY_VERIFY (m_look->made());
        QVERIFY (m_look->ground() != before);
        QVERIFY (hue->property ("strong").toDouble() > 0.7);
        auto* keep = named (page, "label", "Cancel");
        QVERIFY (keep);
        press (keep, { 20, 14 });
        QTRY_VERIFY (! m_look->making());
        QCOMPARE (m_look->ground(), before);
        m_look->setTheme (0);
        page->setParentItem (nullptr);
    }

    void everythingDoneCanBeUndone()
    {
        Files f;
        const auto music = m_home.path() + "/Music";
        const auto write = [] (const QString& p, const char* t) { QFile x (p); QVERIFY (x.open (QIODevice::WriteOnly)); x.write (t); };
        const auto read = [] (const QString& p) { QFile x (p); return x.open (QIODevice::ReadOnly) ? x.readAll() : QByteArray ("gone"); };
        write (music + "/a.wav", "one");
        write (music + "/Old/a.wav", "older");

        // Moved beside one of the same name, neither is lost.
        f.move ({ music + "/a.wav" }, music + "/Old");
        QCOMPARE (read (music + "/Old/a.wav"), "older");
        QCOMPARE (read (music + "/Old/a 2.wav"), "one");
        f.undo();
        QCOMPARE (read (music + "/a.wav"), "one");

        QVERIFY (! f.rename (music + "/a.wav", "Old")["wrong"].toString().isEmpty());
        QVERIFY (! f.rename (music + "/a.wav", "../x")["wrong"].toString().isEmpty());
        f.rename (music + "/a.wav", "b.wav");
        f.bin ({ music + "/b.wav" });
        QCOMPARE (read (music + "/b.wav"), "gone");
        f.undo();
        QCOMPARE (read (music + "/b.wav"), "one");
        f.undo();
        QCOMPARE (read (music + "/a.wav"), "one");

        // A folder into itself: nothing happens.
        f.move ({ music + "/Old" }, music + "/Old");
        QVERIFY (QDir (music + "/Old").exists());
        QVERIFY (! f.canUndo());
        QCOMPARE (f.steps (music + "/Old").size(), 3);
    }

    void inAMusiciansOrder()
    {
        QDir (m_home.path()).mkpath ("Takes/Zed");
        for (const auto* n : { "Take 10.wav", "take 2.wav", "Take 1.wav" }) { QFile x (m_home.path() + "/Takes/" + n); QVERIFY (x.open (QIODevice::WriteOnly)); }
        QStringList names;
        for (const auto& v : Files().list (m_home.path() + "/Takes")) names << v.toMap()["name"].toString();
        QCOMPARE (names, QStringList ({ "Zed", "Take 1.wav", "take 2.wav", "Take 10.wav" }));
    }

    // Changing from Kinds to Folders asks for the way to “Drum Loop”, for a
    // moment: it climbed for ever, and took all the memory there was.
    void onlyAPathHasSteps()
    {
        for (const auto* p : { "Drum Loop", "Music/Takes", ".", "" }) QVERIFY (Files().steps (p).isEmpty());
        const auto way = Files().steps (m_home.path() + "/Takes");
        QCOMPARE (way.size(), 2);
        QCOMPARE (way[0].toMap()["name"].toString(), "Home");
        QCOMPARE (Files().steps ("/nix/store").size(), 3);
    }

    // Someone who presses slowly still pressed it.
    void aSlowPressIsAPress()
    {
        QQmlEngine e;
        for (const auto* at : { KOS_QT "/qt-6/qml", KOS_QT "/qml", KOS_QT "/../qml" }) e.addImportPath (at);
        for (const auto* part : { "Press", "Switch" })
        {
            QQmlComponent c (&e, QUrl::fromLocalFile (QStringLiteral (KOS_QML "/parts/%1.qml").arg (part)));
            QScopedPointer<QObject> made (c.createWithInitialProperties ({ { "label", "On" } }));
            QVERIFY2 (made, qPrintable (c.errorString()));
            auto* item = qobject_cast<QQuickItem*> (made.data());
            QQuickWindow w;
            w.resize (300, 100);
            item->setParentItem (w.contentItem());
            item->setSize ({ 200, 28 });
            w.show();
            QVERIFY (QTest::qWaitForWindowExposed (&w));
            QSignalSpy spy (item, qstrcmp (part, "Press") ? SIGNAL (flipped (bool)) : SIGNAL (pressed()));
            const auto middle = item->mapToScene ({ 100, 14 }).toPoint();
            QTest::mousePress (&w, Qt::LeftButton, {}, middle);
            QTest::qWait (1100);
            QTest::mouseRelease (&w, Qt::LeftButton, {}, middle);
            QTRY_COMPARE (spy.count(), 1);
            item->setParentItem (nullptr);
        }
    }

private:
    QTemporaryDir m_home;
    Look* m_look = nullptr;
    NoDesk m_desk;
};

int main (int argc, char** argv)
{
    qputenv ("QT_QPA_PLATFORM", "offscreen");
    qputenv ("QT_QUICK_BACKEND", "software");
    QGuiApplication app (argc, argv);
    UiTest t;
    return QTest::qExec (&t, argc, argv);
}
#include "test.moc"
