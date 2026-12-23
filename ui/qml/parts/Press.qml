import QtQuick
import Kalibre

// The house button: light grey, raised off the ground, dark ink. The accent
// when it's on, and only then.
Rectangle {
    id: me
    property string label
    property string icon
    property bool on: false
    property bool toggles: false
    property string about: label
    signal pressed()
    readonly property bool lit: point.hovered
    readonly property bool held: tap.pressed

    implicitHeight: Look.px(28)
    implicitWidth: Math.max(implicitHeight, row.implicitWidth + Look.px(label ? 24 : 12))
    radius: Look.px(6)
    opacity: enabled ? 1 : 0.45
    color: on ? (held ? Look.accentHeld : lit ? Look.accentHover : Look.accent)
              : (held ? Look.controlHeld : lit ? Look.controlHover : Look.control)
    Behavior on color { enabled: Look.fades; ColorAnimation { duration: 140 } }

    activeFocusOnTab: true
    Accessible.role: toggles ? Accessible.CheckBox : Accessible.Button
    Accessible.name: about
    Accessible.checkable: toggles
    Accessible.checked: on
    Accessible.onPressAction: pressed()
    Keys.onSpacePressed: pressed()
    Keys.onReturnPressed: pressed()
    Keys.onEnterPressed: pressed()

    Row {
        id: row
        anchors.centerIn: parent
        spacing: Look.px(6)
        Icon { visible: me.icon; name: me.icon; color: Look.ink; size: Look.px(15); anchors.verticalCenter: parent.verticalCenter }
        Words { visible: me.label; text: me.label; color: Look.ink; anchors.verticalCenter: parent.verticalCenter }
    }
    HoverHandler { id: point }
    TapHandler { id: tap; gesturePolicy: TapHandler.ReleaseWithinBounds; onTapped: me.pressed() }
    Ring {}
}
