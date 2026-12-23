#include "bus.h"
#include "files.h"
#include "look.h"
#include <QDir>
#include <QGuiApplication>
#include <QQmlComponent>
#include <QQmlEngine>
#include <QQuickItem>
#include <QQuickWindow>
#include <QSignalSpy>
#include <QTemporaryDir>
#include <QtTest>

class UiTest : public QObject
{
    Q_OBJECT
private slots:
    void initTestCase()
    {
        qputenv ("HOME", m_home.path().toUtf8());
        qputenv ("XDG_DATA_HOME", (m_home.path() + "/.local/share").toUtf8());
        QDir (m_home.path()).mkpath ("Music/Old");
    }

    // The rule the family keeps: every word 7:1 on what it sits on, in every
    // theme; edges 3:1; the greys' own bias in the first.
    void wordsReadInEveryTheme()
    {
        Look l (m_home.path() + "/look.json");
        for (int t = 0; t < l.names().size(); ++t)
        {
            l.setTheme (t);
            const auto name = l.names()[t].toUtf8();
            const auto reads = [&] (const QColor& words, const QColor& on, double least, const char* what) {
                const double c = Look::contrast (words, on);
                QVERIFY2 (c >= least, qPrintable (QStringLiteral ("%1: %2 is %3:1").arg (name, what).arg (c)));
            };
            for (const auto& on : { l.ground(), l.sunken(), l.bar(), l.roll() })
            {
                reads (l.text(), on, 7, "text");
                reads (l.textDim(), on, 7, "dim text");
                reads (l.warnText(), on, 7, "warnings");
                reads (l.edge(), on, 3, "edges");
                reads (l.accent(), on, t == 4 ? 1.3 : 3, "the accent as a mark"); // Porcelain's is a fill, with ink on it
            }
            reads (l.text(), l.raised(), 7, "text on menus");
            reads (l.textOnRaised(), l.raised(), 7, "dim text on menus");
            for (const auto& on : { l.accent(), l.accentHover(), l.control(), l.controlHover() }) reads (l.ink(), on, 7, "ink on a button");
        }
        l.setTheme (0);
        QCOMPARE (l.accent(), QColor ("#FFF200"));
        for (const auto& g : { l.ground(), l.control(), l.text(), l.rule() }) QVERIFY (g.red() < g.green() && g.green() < g.blue());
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
        Look l (m_home.path() + "/press.json");
        qmlRegisterSingletonInstance ("Kalibre", 1, 0, "Look", &l);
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
