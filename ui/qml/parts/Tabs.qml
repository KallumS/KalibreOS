import QtQuick
import Kalibre

// One of a few, as a row of buttons that wraps when it has to.
Flow {
    id: me
    property var choices: []        // words, or {label, value}
    property var value
    signal chosen(var value)
    spacing: Look.px(6)
    Repeater {
        model: me.choices
        Press {
            required property var modelData
            readonly property var its: modelData.value !== undefined ? modelData.value : modelData
            label: modelData.label !== undefined ? modelData.label : String(modelData)
            on: me.value === its
            toggles: true
            onPressed: me.chosen(its)
        }
    }
}
