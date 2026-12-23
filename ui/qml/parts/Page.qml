import QtQuick
import Kalibre

// A page of Settings: a column, and a way to ask a service.
Column {
    property var settings: Window.window      // Settings.qml: ask(), say()
    spacing: Look.px(12)
    function ask(service, method, params, then) { settings.ask(service, method, params, then) }
}
