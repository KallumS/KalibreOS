import QtQuick
import Kalibre

// A row of a list, two lines, as Kalibre's browser has.
Rectangle {
    id: me
    property string title
    property string under
    property string side
    property string icon
    property bool on: false         // chosen
    signal pressed()
    signal twice()
    default property alias more: extra.data
    height: Look.px(under ? 46 : 32)
    radius: Look.px(5)
    color: on ? Look.rule : over.hovered ? Look.raised : "transparent"
    activeFocusOnTab: true
    Accessible.role: Accessible.ListItem
    Accessible.name: title
    Accessible.description: under + " " + side
    Accessible.selected: on
    Keys.onSpacePressed: pressed()
    Keys.onReturnPressed: twice()
    Icon { id: sign; visible: me.icon; name: me.icon; size: Look.px(18); color: me.on ? Look.text : Look.textDim; x: Look.px(10); anchors.verticalCenter: parent.verticalCenter }
    Column {
        anchors { left: parent.left; leftMargin: Look.px(me.icon ? 38 : 12); right: right.left; rightMargin: Look.px(10); verticalCenter: parent.verticalCenter }
        Words { text: me.title; width: parent.width }
        Words { visible: me.under; text: me.under; dim: true; points: 11.5; width: parent.width }
    }
    Row {
        id: right
        spacing: Look.px(8)
        anchors { right: parent.right; rightMargin: Look.px(12); verticalCenter: parent.verticalCenter }
        Words { visible: me.side; text: me.side; dim: true; points: 11.5; anchors.verticalCenter: parent.verticalCenter }
        Row { id: extra; spacing: Look.px(6); anchors.verticalCenter: parent.verticalCenter }
    }
    HoverHandler { id: over }
    TapHandler { gesturePolicy: TapHandler.ReleaseWithinBounds; onTapped: { me.forceActiveFocus(); me.pressed() } onDoubleTapped: me.twice() }
    Rectangle { anchors.fill: parent; radius: parent.radius; color: "transparent"; border.color: Look.focus; border.width: Look.px(2); visible: me.activeFocus }
}
