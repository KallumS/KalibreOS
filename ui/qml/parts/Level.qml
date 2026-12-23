import QtQuick
import Kalibre

// A slider, 0 to 1. Yellow only while it's held.
Item {
    id: me
    property real value: 0
    property string about: "Volume"
    readonly property bool held: drag.active || tap.pressed
    signal moved(real value)
    readonly property real radius: Look.px(6)
    implicitHeight: Look.px(24)
    implicitWidth: Look.px(200)
    activeFocusOnTab: true
    Accessible.role: Accessible.Slider
    Accessible.name: about
    function to(x) { moved(Math.max(0, Math.min(1, (x - grab.width / 2) / (width - grab.width)))) }
    Keys.onLeftPressed: moved(Math.max(0, value - 0.05))
    Keys.onRightPressed: moved(Math.min(1, value + 0.05))
    Rectangle {
        anchors { left: parent.left; right: parent.right; verticalCenter: parent.verticalCenter }
        height: Look.px(6); radius: height / 2
        color: Look.sunken
        border.color: Look.edge; border.width: Look.px(1)
        Rectangle { width: grab.x + grab.width / 2; height: parent.height; radius: height / 2; color: Look.edge }
    }
    Rectangle {
        id: grab
        width: Look.px(16); height: width; radius: width / 2
        anchors.verticalCenter: parent.verticalCenter
        x: me.value * (me.width - width)
        color: me.held ? Look.accent : Look.control
    }
    DragHandler { id: drag; target: null; yAxis.enabled: false; onCentroidChanged: if (active) me.to(centroid.position.x) }
    TapHandler { id: tap; onTapped: (e) => me.to(e.position.x) }
    WheelHandler { onWheel: (e) => me.moved(Math.max(0, Math.min(1, me.value + e.angleDelta.y / 2400))) }
    Ring {}
}
