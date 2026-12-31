import QtQuick
import Kalibre

// A theme, as a small picture of the desk in it. The one in use has a tick
// too: never by colour alone.
Item {
    id: me
    required property int place
    readonly property bool on: Look.theme === place
    readonly property var c: (Look.names, n => Look.swatch(place, n))
    signal twice()
    width: Look.px(152); height: Look.px(112)
    activeFocusOnTab: true
    Accessible.role: Accessible.RadioButton
    Accessible.name: Look.names[place] || ""
    Accessible.checked: on
    Accessible.onPressAction: Look.theme = place
    Keys.onSpacePressed: Look.theme = place
    Keys.onReturnPressed: Look.theme = place
    Rectangle {
        anchors.fill: small; anchors.margins: -Look.px(me.on ? 3 : 1.5)
        radius: small.radius + Look.px(3); color: me.on ? Look.accent : Look.edge; visible: me.on || over.hovered
    }
    Rectangle {
        id: small
        x: Look.px(4); y: Look.px(4); width: parent.width - Look.px(8); height: Look.px(80); radius: Look.px(5)
        color: me.c("ground"); border.color: me.c("edge")
        // A list with one chosen, some words, two buttons: one on.
        Rectangle { x: Look.px(7); y: Look.px(7); width: Look.px(44); height: Look.px(66); radius: Look.px(3); color: me.c("sunken")
            Rectangle { y: Look.px(17); width: parent.width; height: Look.px(11); color: me.c("rule") }
            Repeater { model: 5; Rectangle { required property int index; x: Look.px(5); y: Look.px(7 + 12.5 * index); width: Look.px([28, 32, 22, 30, 25][index]); height: Look.px(4); radius: Look.px(2); color: me.c(index < 2 ? "text" : "textDim") } }
        }
        Rectangle { x: Look.px(60); y: Look.px(11); width: Look.px(46); height: Look.px(6); radius: Look.px(3); color: me.c("text") }
        Rectangle { x: Look.px(60); y: Look.px(23); width: Look.px(72); height: Look.px(4); radius: Look.px(2); color: me.c("textDim") }
        Rectangle { x: Look.px(60); y: Look.px(33); width: Look.px(76); height: Look.px(18); radius: Look.px(3); color: me.c("raised"); border.color: me.c("rule") }
        Rectangle { x: Look.px(60); y: Look.px(58); width: Look.px(34); height: Look.px(14); radius: Look.px(4); color: me.c("control") }
        Rectangle { x: Look.px(100); y: Look.px(58); width: Look.px(34); height: Look.px(14); radius: Look.px(4); color: me.c("accent") }
    }
    Words { text: (me.on ? "✓ " : "") + (Look.names[me.place] || ""); bold: me.on; horizontalAlignment: Text.AlignHCenter; anchors { left: parent.left; right: parent.right; bottom: parent.bottom; bottomMargin: Look.px(3) } }
    HoverHandler { id: over }
    Tap { onTapped: Look.theme = me.place; onDoubleTapped: me.twice() }
    Rectangle { anchors.fill: parent; radius: Look.px(7); color: "transparent"; border { color: Look.focus; width: Look.px(2) } visible: me.activeFocus }
}
