// kos-ui: KalibreOS's own windows. One program, run once for each part:
//
//     kos-ui bar          the desk: the menu bar, its panels, questions, messages
//     kos-ui explorer [FOLDER]
//     kos-ui settings [PAGE]
//     kos-ui render PART OUT.png [WIDTHxHEIGHT] [JSON]   a picture of it, for looking at changes
//
// Each is a process of its own, so one crashing leaves the others. What they
// look like is in qml/; KOS_QML runs another copy of it.

#include "bus.h"
#include "files.h"
#include "look.h"
#include <LayerShellQt/Window>
#include <QDir>
#include <QGuiApplication>
#include <QJsonDocument>
#include <QLocalServer>
#include <QLocalSocket>
#include <QLockFile>
#include <QProcess>
#include <QQmlApplicationEngine>
#include <QQmlContext>
#include <QQuickItem>
#include <QQuickWindow>
#include <QSaveFile>
#include <QStandardPaths>
#include <QTimer>
#include <cstdio>

using Layer = LayerShellQt::Window;

// What the windows ask of the desktop itself.
class Desk : public QObject
{
    Q_OBJECT
    Q_PROPERTY (QString part READ part CONSTANT)
    Q_PROPERTY (QVariant show READ show CONSTANT)
    Q_PROPERTY (bool rendering READ rendering CONSTANT)
public:
    QString m_part;
    QVariant m_show;
    bool m_rendering = false;
    QString part() const { return m_part; }
    QVariant show() const { return m_show; }
    bool rendering() const { return m_rendering; }

    // Pins a window to the desk. where: "bar", "panel", "top", "ground".
    Q_INVOKABLE void place (QQuickWindow* w, const QString& where, int gap = 0)
    {
        if (m_rendering || ! w || ! QGuiApplication::platformName().startsWith ("wayland")) return;
        auto* l = Layer::get (w);
        l->setScope ("kalibre-" + where);
        if (where == "ground")
        {
            l->setLayer (Layer::LayerBackground);
            l->setAnchors (Layer::Anchors (Layer::AnchorTop | Layer::AnchorBottom | Layer::AnchorLeft | Layer::AnchorRight));
            l->setExclusiveZone (-1);
            l->setKeyboardInteractivity (Layer::KeyboardInteractivityNone);
        }
        else if (where == "bar")
        {
            l->setLayer (Layer::LayerTop);
            l->setAnchors (Layer::Anchors (Layer::AnchorTop | Layer::AnchorBottom | Layer::AnchorLeft));
            l->setExclusiveZone (w->width());
            l->setKeyboardInteractivity (Layer::KeyboardInteractivityOnDemand);
        }
        else
        {
            l->setLayer (Layer::LayerOverlay);
            l->setAnchors (where == "panel" ? Layer::Anchors (Layer::AnchorTop | Layer::AnchorBottom | Layer::AnchorLeft) : Layer::Anchors (Layer::AnchorTop));
            l->setMargins ({ 0, gap, 0, 0 });
            l->setKeyboardInteractivity (Layer::KeyboardInteractivityOnDemand);
        }
    }
    // How much of the edge is the bar's. Not the window's own width: that's the desk's to change.
    Q_INVOKABLE void widen (QQuickWindow* w, int wide) { if (! m_rendering && w) Layer::get (w)->setExclusiveZone (wide); }

    Q_INVOKABLE void explorer (const QString& folder = {}) { start ("kos-ui", folder.isEmpty() ? QStringList { "explorer" } : QStringList { "explorer", folder }); }
    Q_INVOKABLE void settings (const QString& page = {}) { start ("kos-ui", page.isEmpty() ? QStringList { "settings" } : QStringList { "settings", page }); }
    // Brings a running app's window to the front.
    Q_INVOKABLE void raise (const QString& id) { start ("wlrctl", { "toplevel", "focus", "app_id:" + id }); }
    Q_INVOKABLE void lock() { start ("kos-lock", {}); }
    // labwc reads its keyboard from here, now and at every start.
    static QString labwc() { return QStandardPaths::writableLocation (QStandardPaths::GenericConfigLocation) + "/labwc/environment"; }
    Q_INVOKABLE QString keyboard() const
    {
        QFile f (labwc());
        if (f.open (QIODevice::ReadOnly))
            for (const auto& line : f.readAll().split ('\n'))
                if (line.startsWith ("XKB_DEFAULT_LAYOUT=")) return QString::fromUtf8 (line.mid (19)).trimmed();
        return "us";
    }
    Q_INVOKABLE void setKeyboard (const QString& layout)
    {
        QDir().mkpath (QFileInfo (labwc()).path());
        QSaveFile f (labwc());
        if (! f.open (QIODevice::WriteOnly)) return;
        f.write ("XKB_DEFAULT_LAYOUT=" + layout.toUtf8() + "\n");
        if (f.commit()) start ("labwc", { "--reconfigure" });
    }
    Q_INVOKABLE void ready()
    {
        // The start-up check (kos-system health) looks for this.
        QFile f (QStandardPaths::writableLocation (QStandardPaths::RuntimeLocation) + "/kalibre/desk");
        if (! m_rendering && f.open (QIODevice::WriteOnly)) f.write ("here\n");
    }

signals:
    void asked (const QString& what);     // opened again while already open

private:
    static void start (const QString& p, const QStringList& a) { QProcess::startDetached (p, a); }
};

static int render (QQmlApplicationEngine& engine, const QString& out, QSize size)
{
    auto* w = qobject_cast<QQuickWindow*> (engine.rootObjects().value (0));
    if (! w) return 1;
    if (size.isValid()) w->resize (size);
    w->show();
    // Long enough for the services to answer and the first pictures to load.
    QTimer::singleShot (qEnvironmentVariableIntValue ("KOS_RENDER_MS") ?: 2500, w, [w, out] { qApp->exit (w->grabWindow().save (out) ? 0 : 1); });
    return qApp->exec();
}

int main (int argc, char** argv)
{
    QStringList args;
    for (int i = 1; i < argc; ++i) args << QString::fromLocal8Bit (argv[i]);
    Desk desk;
    if (args.value (0) == "render")
    {
        desk.m_rendering = true;
        qputenv ("QT_QPA_PLATFORM", "offscreen");
        QQuickWindow::setGraphicsApi (QSGRendererInterface::Software);
        args.removeFirst();
    }
    desk.m_part = args.value (0, "explorer");
    if (! QStringList { "bar", "explorer", "settings" }.contains (desk.m_part))
    {
        std::fprintf (stderr, "kos-ui bar | explorer [FOLDER] | settings [PAGE]\n");
        return 2;
    }

    // Qt takes a window whose picture is slow to appear (0.1 s) for a hidden
    // one, and draws it again once it's back: for ever, on a slow graphics card.
    if (qEnvironmentVariableIsEmpty ("QT_WAYLAND_FRAME_CALLBACK_TIMEOUT")) qputenv ("QT_WAYLAND_FRAME_CALLBACK_TIMEOUT", "5000");
    QGuiApplication app (argc, argv);
    app.setOrganizationName ("Kalibre");
    app.setApplicationName ("kos-ui");
    app.setDesktopFileName ("org.kalibre." + desk.m_part);
    app.setApplicationDisplayName (desk.m_part == "settings" ? "Settings" : desk.m_part == "explorer" ? "Explorer" : "KalibreOS");
    QFont font ("Inter");
    font.setStyleHint (QFont::SansSerif);
    app.setFont (font);

    // Only one desk.
    QLockFile lock (QStandardPaths::writableLocation (QStandardPaths::RuntimeLocation) + "/kalibre-desk.lock");
    if (desk.m_part == "bar" && ! desk.m_rendering && ! lock.tryLock (0)) return 0;

    // One Explorer and one Settings: opened again, the open one goes there and comes forward.
    QLocalServer door;
    if (desk.m_part != "bar" && ! desk.m_rendering)
    {
        const auto name = QStandardPaths::writableLocation (QStandardPaths::RuntimeLocation) + "/kalibre/ui-" + desk.m_part;
        QLocalSocket there;
        there.connectToServer (name);
        if (there.waitForConnected (500))
        {
            there.write (args.value (1).toUtf8() + "\n");
            there.waitForBytesWritten (500);
            desk.raise (app.desktopFileName());
            return 0;
        }
        QLocalServer::removeServer (name);
        door.setSocketOptions (QLocalServer::UserAccessOption);
        door.listen (name);
        QObject::connect (&door, &QLocalServer::newConnection, &desk, [&]
        {
            auto* s = door.nextPendingConnection();
            QObject::connect (s, &QLocalSocket::readyRead, &desk, [&desk, s] { if (s->canReadLine()) emit desk.asked (QString::fromUtf8 (s->readLine()).trimmed()); });
            QObject::connect (s, &QLocalSocket::disconnected, s, &QObject::deleteLater);
        });
    }

    if (desk.m_rendering)
        desk.m_show = QJsonDocument::fromJson (args.value (3).toUtf8()).toVariant();
    else if (args.size() > 1)
        desk.m_show = QVariantMap { { "at", args[1] }, { "page", args[1] } };

    const auto data = qEnvironmentVariable ("KOS_DATA", QDir::homePath() + "/.local/share/kalibre");
    Look look (data + "/look.json");
    Bus bus;
    Files files;
    qmlRegisterSingletonInstance ("Kalibre", 1, 0, "Look", &look);
    qmlRegisterSingletonInstance ("Kalibre", 1, 0, "Bus", &bus);
    qmlRegisterSingletonInstance ("Kalibre", 1, 0, "Files", &files);
    qmlRegisterSingletonInstance ("Kalibre", 1, 0, "Desk", &desk);

    QQmlApplicationEngine engine;
    const auto qml = qEnvironmentVariable ("KOS_QML", KOS_QML);
    const QHash<QString, QString> main { { "bar", "Bar.qml" }, { "explorer", "Explorer.qml" }, { "settings", "Settings.qml" } };
    engine.load (QUrl::fromLocalFile (qml + "/" + main[desk.m_part]));
    if (engine.rootObjects().isEmpty()) return 1;

    if (desk.m_rendering)
    {
        const auto wh = args.value (2).split ('x');
        return render (engine, args.value (1, "out.png"), wh.size() == 2 ? QSize (wh[0].toInt(), wh[1].toInt()) : QSize());
    }
    return app.exec();
}

#include "main.moc"
