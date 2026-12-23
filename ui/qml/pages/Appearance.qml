import QtQuick
import Kalibre
import "../parts"

Page {
    id: me
    Part { text: "Theme"; topPadding: 0 }
    Flow {
        width: parent.width; spacing: Look.px(10)
        Repeater {
            model: Look.names
            Rectangle {
                id: t
                required property string modelData
                required property int index
                readonly property bool on: Look.theme === index
                width: Look.px(150); height: Look.px(74); radius: Look.px(8)
                color: Look.swatch(index, false)
                border { color: on || activeFocus ? Look.focus : Look.rule; width: on ? Look.px(2) : 1 }
                activeFocusOnTab: true
                Accessible.role: Accessible.RadioButton
                Accessible.name: modelData
                Accessible.checked: on
                Keys.onSpacePressed: Look.theme = index
                Rectangle { width: Look.px(26); height: Look.px(14); radius: Look.px(4); color: Look.swatch(t.index, true); x: Look.px(12); y: Look.px(12) }
                Icon { visible: t.on; name: "tick"; size: Look.px(16); color: Look.swatch(t.index, true); anchors { right: parent.right; rightMargin: Look.px(12); top: parent.top; topMargin: Look.px(11) } }
                Words { text: t.modelData; color: t.color.hslLightness > 0.5 ? "#14171C" : "#F2F4F7"; x: Look.px(12); anchors { bottom: parent.bottom; bottomMargin: Look.px(10) } }
                TapHandler { onTapped: Look.theme = t.index }
            }
        }
    }
    Hint { text: "Every theme keeps every word readable. Apps made for KalibreOS follow it." }
    Part { text: "Text Size" }
    Tabs { value: Look.size; choices: Look.sizes.map(s => ({ label: s + "%", value: s })); onChosen: v => Look.size = v }
    Switch { width: parent.width; label: "Fade between states"; about: "Switch it off and everything changes at once."; on: Look.fades; onFlipped: v => Look.fades = v }
}
