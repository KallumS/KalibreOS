import QtQuick
import QtQuick.Window
import Kalibre
import "parts"

// Settings: every page has the same shape, a list of pages at the left and one
// column at the right. A change is made at once; there's no OK to look for.
Window {
    id: win
    width: 1180; height: 820
    minimumWidth: Look.px(640); minimumHeight: Look.px(420)
    visible: true
    color: Look.ground
    title: page + " — Settings"
    property string page: Desk.show && Desk.show.page ? Desk.show.page : "Sound"
    readonly property var pages: [
        ["Sound", "sound"], ["Connections", "plug"], ["Network", "globe"], ["Bluetooth", "bluetooth"], ["Apps", "apps"], ["Permissions", "lock"],
        ["AI Control", "ai"], ["Files", "folder"], ["Appearance", "look"], ["Keyboard and Time", "keyboard"], ["Updates", "update"], ["Activity", "list"], ["Install", "drive"]
    ]
    // Asks a service; what goes wrong is said at the top.
    function ask(service, method, params, then) {
        Bus.call(service, method, params || {}, (r, wrong) => { if (wrong !== undefined) message.say({ wrong: wrong }); else if (then) then(r) })
    }
    function say(r) { message.say(r) }
    Connections { target: Desk; function onAsked(what) { if (what) win.page = what; win.requestActivate() } }
    Component.onCompleted: { for (const s of ["audio", "apps", "permit", "mcp", "system", "log", "index"]) Bus.listen(s) }

    Message { id: message; width: parent.width }
    Rectangle {
        id: side
        anchors { top: message.bottom; bottom: parent.bottom; left: parent.left; margins: Look.px(14) }
        width: Look.px(230); radius: Look.px(6); color: Look.sunken
        ListView {
            id: list
            anchors { fill: parent; margins: Look.px(4) }
            model: win.pages; clip: true; boundsBehavior: Flickable.StopAtBounds
            delegate: Row2 { required property var modelData; width: list.width; height: Look.px(36); title: modelData[0]; icon: modelData[1]; on: win.page === modelData[0]; onPressed: win.page = modelData[0] }
        }
    }
    Words { id: head; text: win.page; bold: true; points: 20; anchors { top: message.bottom; topMargin: Look.px(18); left: side.right; leftMargin: Look.px(26) } }
    Flickable {
        id: flick
        anchors { top: head.bottom; topMargin: Look.px(14); bottom: parent.bottom; left: side.right; leftMargin: Look.px(26); right: parent.right; rightMargin: Look.px(12) }
        contentHeight: body.height + Look.px(24); contentWidth: width; clip: true
        boundsBehavior: Flickable.StopAtBounds
        Loader {
            id: body
            width: Math.min(flick.width - Look.px(20), Look.px(["Connections", "Activity"].indexOf(win.page) >= 0 ? 860 : 660))
            source: "pages/" + win.page.replace(/ /g, "") + ".qml"
            onLoaded: { flick.contentY = 0; item.width = Qt.binding(() => body.width) }
        }
    }
    Scroll { of: flick }
}
