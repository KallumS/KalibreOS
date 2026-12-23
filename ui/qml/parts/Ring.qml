import QtQuick
import Kalibre

// Where the keyboard is: near-white, never the accent, which means "on".
Rectangle {
    anchors.fill: parent
    anchors.margins: -Look.px(3)
    radius: parent.radius + Look.px(3)
    color: "transparent"
    border.color: Look.focus
    border.width: Look.px(2)
    visible: parent.activeFocus && parent.enabled
}
