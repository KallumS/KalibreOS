import QtQuick
import Kalibre

// Picking a colour: how strong across and how bright up, the hue on the strip
// below. The arrow keys move the shade; with Shift, the hue.
Item {
    id: me
    property color colour: "#808080"
    signal picked(color colour)
    property real hue: 0
    property real strong: 0
    property real bright: 0
    readonly property color now: Qt.hsva(hue, strong, bright, 1)
    implicitHeight: Look.px(230)
    activeFocusOnTab: true
    Accessible.role: Accessible.ColorChooser
    Accessible.name: "Colour picker"
    Accessible.description: "The arrow keys move the shade; with Shift, the hue."
    // From elsewhere: a grey keeps the hue that was there, or it would jump to red.
    onColourChanged: take()
    Component.onCompleted: take()
    function take() {
        if (colour.toString() === now.toString()) return
        if (colour.hsvSaturation > 0.001 && colour.hsvValue > 0.001) hue = Math.max(0, colour.hsvHue)
        if (colour.hsvValue > 0.001) strong = colour.hsvSaturation
        bright = colour.hsvValue
    }
    function limit(v, most) { return Math.max(0, Math.min(most, v)) }
    Keys.onPressed: e => {
        const dx = e.key === Qt.Key_Right ? 1 : e.key === Qt.Key_Left ? -1 : 0, dy = e.key === Qt.Key_Up ? 1 : e.key === Qt.Key_Down ? -1 : 0
        if (!dx && !dy) return
        e.accepted = true
        if (e.modifiers & Qt.ShiftModifier) hue = limit(hue + 0.01 * (dx + dy), 0.999)
        else { strong = limit(strong + 0.02 * dx, 1); bright = limit(bright + 0.02 * dy, 1) }
        picked(now)
    }
    Rectangle {
        id: square
        anchors { top: parent.top; left: parent.left; right: parent.right; bottom: strip.top; bottomMargin: Look.px(12) }
        gradient: Gradient { orientation: Gradient.Horizontal; GradientStop { position: 0; color: "#ffffff" } GradientStop { position: 1; color: Qt.hsva(me.hue, 1, 1, 1) } }
        Rectangle { anchors.fill: parent; gradient: Gradient { GradientStop { position: 0; color: "#00000000" } GradientStop { position: 1; color: "#ff000000" } } }
        Rectangle { anchors.fill: parent; color: "transparent"; border.color: Look.edge }
        Knob { x: me.strong * square.width - width / 2; y: (1 - me.bright) * square.height - height / 2; color: me.now }
        MouseArea {
            anchors.fill: parent
            preventStealing: true // the page would scroll instead
            onPressed: m => { me.forceActiveFocus(); at(m) }
            onPositionChanged: m => at(m)
            function at(m) { me.strong = me.limit(m.x / width, 1); me.bright = me.limit(1 - m.y / height, 1); me.picked(me.now) }
        }
    }
    Rectangle {
        id: strip
        anchors { left: parent.left; right: parent.right; bottom: parent.bottom }
        height: Look.px(18)
        gradient: Gradient {
            orientation: Gradient.Horizontal
            GradientStop { position: 0; color: "#ff0000" } GradientStop { position: 1 / 6; color: "#ffff00" } GradientStop { position: 2 / 6; color: "#00ff00" }
            GradientStop { position: 3 / 6; color: "#00ffff" } GradientStop { position: 4 / 6; color: "#0000ff" } GradientStop { position: 5 / 6; color: "#ff00ff" }
            GradientStop { position: 1; color: "#ff0000" }
        }
        Rectangle { anchors.fill: parent; color: "transparent"; border.color: Look.edge }
        Knob { x: me.hue * strip.width - width / 2; anchors.verticalCenter: parent.verticalCenter; color: Qt.hsva(me.hue, 1, 1, 1) }
        MouseArea {
            anchors.fill: parent
            preventStealing: true
            onPressed: m => { me.forceActiveFocus(); at(m) }
            onPositionChanged: m => at(m)
            function at(m) { me.hue = me.limit(m.x / width, 0.999); me.picked(me.now) }
        }
    }
    Ring {}
    // Black and white both, so it's seen on any colour.
    component Knob: Rectangle {
        width: Look.px(18); height: width; radius: width / 2
        border { color: "#000000"; width: Look.px(3) }
        Rectangle { anchors { fill: parent; margins: Look.px(1) } radius: width / 2; color: "transparent"; border { color: "#ffffff"; width: Look.px(1.5) } }
    }
}
