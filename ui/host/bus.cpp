#include "bus.h"
#include <QJSEngine>
#include <QJsonDocument>
#include <QJsonObject>
#include <QStandardPaths>
#include <QtQml/qqml.h>

QString Bus::path (const QString& s)
{
    if (const auto dir = qEnvironmentVariable ("KOS_RUN"); ! dir.isEmpty()) return dir + "/" + s + ".sock";
    if (s == "log" || s == "system") return "/run/kalibre/" + s + ".sock";
    return QStandardPaths::writableLocation (QStandardPaths::RuntimeLocation) + "/kalibre/" + s + ".sock";
}

Bus::Line& Bus::line (const QString& s)
{
    Line& l = m_lines[s];
    if (! l.socket)
    {
        l.socket = new QLocalSocket (this);
        connect (l.socket, &QLocalSocket::connected, this, [this, s] {
            Line& n = m_lines[s];
            if (n.listening) n.socket->write ("{\"id\":0,\"method\":\"subscribe\"}\n");
            n.socket->write (std::exchange (n.waiting, {}));
            if (n.listening) emit event (s, "back", {});
        });
        connect (l.socket, &QLocalSocket::readyRead, this, [this, s] { read (s); });
        connect (l.socket, &QLocalSocket::disconnected, this, [this, s] { lost (s); });
        connect (l.socket, &QLocalSocket::errorOccurred, this, [this, s] { if (m_lines[s].socket->state() != QLocalSocket::ConnectedState) lost (s); });
    }
    if (l.socket->state() == QLocalSocket::UnconnectedState) l.socket->connectToServer (path (s));
    return l;
}

void Bus::call (const QString& s, const QString& method, const QVariant& params, const QJSValue& done)
{
    const int id = ++m_next;
    const auto v = params.metaType() == QMetaType::fromType<QJSValue>() ? params.value<QJSValue>().toVariant() : params;
    const auto text = QJsonDocument (QJsonObject { { "id", id }, { "method", method }, { "params", QJsonValue::fromVariant (v) } }).toJson (QJsonDocument::Compact) + "\n";
    // Kept before the socket is touched: it can fail before `line` returns.
    m_lines[s].asked[id] = done;
    const bool there = m_lines[s].socket && m_lines[s].socket->state() == QLocalSocket::ConnectedState;
    if (! there) m_lines[s].waiting += text;
    Line& l = line (s);
    if (there) l.socket->write (text);
}

void Bus::listen (const QString& s)
{
    m_lines[s].listening = true;
    line (s);
}

void Bus::read (const QString& s)
{
    while (m_lines[s].socket->canReadLine())
    {
        const auto o = QJsonDocument::fromJson (m_lines[s].socket->readLine()).object();
        if (o.contains ("method"))
        {
            emit event (s, o["method"].toString(), o["params"].toVariant());
            continue;
        }
        const auto done = m_lines[s].asked.take (o["id"].toInt());
        auto* js = qjsEngine (this);
        if (! js || ! done.isCallable()) continue;
        if (o.contains ("error"))
            done.call ({ QJSValue (QJSValue::UndefinedValue), o["error"]["message"].toString() });
        else
            done.call ({ js->toScriptValue (o["result"].toVariant()) });
    }
}

void Bus::lost (const QString& s)
{
    Line& l = m_lines[s];
    l.waiting.clear();
    for (const auto& done : std::exchange (l.asked, {}))
        if (done.isCallable())
            done.call ({ QJSValue (QJSValue::UndefinedValue), QString ("That part of KalibreOS isn’t running. It starts again by itself; try again in a moment.") });
    if (l.listening) QTimer::singleShot (1000, this, [this, s] { line (s); });
}
