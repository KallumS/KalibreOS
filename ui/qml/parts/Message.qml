import QtQuick
import Kalibre

// The message line: what just happened, with Undo. At the top, and there
// until it's dismissed or replaced.
Rectangle {
    id: me
    property string said
    property bool wrong: false
    property bool canUndo: false
    property string about            // what it's of, so it can go once that's put right
    signal undo()
    signal dismissed(string about)
    function say(r) {
        if (!r || (!r.said && !r.wrong)) return
        wrong = !!r.wrong
        said = r.wrong || r.said
        about = r.about || ""
    }
    function settled(what) { if (what && about === what) said = "" }
    height: said ? Math.max(Look.px(36), line.implicitHeight + Look.px(16)) : 0
    visible: height > 0
    color: Look.ground
    Behavior on height { enabled: Look.fades; NumberAnimation { duration: 140 } }
    clip: true
    Accessible.role: Accessible.AlertMessage
    Accessible.name: said
    Icon { id: mark; visible: me.wrong; name: "warn"; color: Look.warnText; size: Look.px(16); anchors { left: parent.left; leftMargin: Look.px(16); verticalCenter: parent.verticalCenter } }
    Words {
        id: line
        anchors { left: parent.left; leftMargin: Look.px(me.wrong ? 40 : 16); right: buttons.left; rightMargin: Look.px(12); verticalCenter: parent.verticalCenter }
        text: me.said
        color: me.wrong ? Look.warnText : Look.text
        wrapMode: Text.Wrap
    }
    Row {
        id: buttons
        spacing: Look.px(8)
        anchors { right: parent.right; rightMargin: Look.px(12); verticalCenter: parent.verticalCenter }
        Press { visible: me.canUndo && !me.wrong; label: "Undo"; icon: "undo"; onPressed: me.undo() }
        Press { icon: "close"; about: "Dismiss"; onPressed: { me.said = ""; me.dismissed(me.about) } }
    }
    Rectangle { visible: me.color.a > 0; anchors { left: parent.left; right: parent.right; bottom: parent.bottom } height: 1; color: Look.rule }
}
