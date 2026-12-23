import QtQuick
import Kalibre

// On or off, with what it's for beside it.
Item {
    id: me
    property string label
    property string about
    property bool on: false
    signal flipped(bool on)
    implicitHeight: words.implicitHeight
    implicitWidth: Look.px(320)
    activeFocusOnTab: true
    readonly property real radius: Look.px(6)
    Accessible.role: Accessible.CheckBox
    Accessible.name: label
    Accessible.description: about
    Accessible.checkable: true
    Accessible.checked: on
    Accessible.onToggleAction: flipped(!on)
    Keys.onSpacePressed: flipped(!on)
    Keys.onReturnPressed: flipped(!on)
    Column {
        id: words
        anchors { left: parent.left; right: track.left; rightMargin: Look.px(16) }
        spacing: Look.px(2)
        Words { text: me.label; width: parent.width; wrapMode: Text.Wrap }
        Words { visible: me.about; text: me.about; dim: true; points: 12; width: parent.width; wrapMode: Text.Wrap }
    }
    Rectangle {
        id: track
        anchors { right: parent.right; top: parent.top }
        width: Look.px(40); height: Look.px(22); radius: height / 2
        color: me.on ? Look.accent : Look.sunken
        border.color: me.on ? Look.accent : Look.edge
        border.width: Look.px(1)
        Behavior on color { enabled: Look.fades; ColorAnimation { duration: 140 } }
        Rectangle {
            width: Look.px(16); height: width; radius: width / 2
            anchors.verticalCenter: parent.verticalCenter
            x: me.on ? parent.width - width - Look.px(3) : Look.px(3)
            color: me.on ? Look.ink : Look.control
            Behavior on x { enabled: Look.fades; NumberAnimation { duration: 140; easing.type: Easing.OutCubic } }
        }
    }
    TapHandler { onTapped: me.flipped(!me.on) }
    Ring {}
}
