// The windows' way to KalibreOS's services (services/bus): a line of JSON
// each way. Nothing here waits, so a slow or missing service never freezes a
// window; when one comes back, the window is told and asks again.
#pragma once
#include <QHash>
#include <QJSValue>
#include <QLocalSocket>
#include <QObject>
#include <QVariant>
#include <QTimer>

class Bus : public QObject
{
    Q_OBJECT
public:
    explicit Bus (QObject* parent = nullptr) : QObject (parent) {}
    // done (result, error): one of them is undefined.
    Q_INVOKABLE void call (const QString& service, const QString& method, const QVariant& params = QVariant(), const QJSValue& done = QJSValue());
    // Hear about changes. `event` comes with each, and "back" when the
    // service (re)starts.
    Q_INVOKABLE void listen (const QString& service);
    static QString path (const QString& service);

signals:
    void event (const QString& service, const QString& what, const QVariant& params);

private:
    struct Line
    {
        QLocalSocket* socket = nullptr;
        QByteArray waiting;            // what to say once it's there
        QHash<int, QJSValue> asked;
        bool listening = false;
    };
    Line& line (const QString& service);
    void read (const QString& service);
    void lost (const QString& service);
    QHash<QString, Line> m_lines;
    int m_next = 0;
};
