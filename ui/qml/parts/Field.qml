import QtQuick
import Kalibre

// Somewhere to type.
Rectangle {
    id: me
    property alias text: input.text
    property alias input: input
    property string hint
    property bool secret: false
    signal entered()
    signal edited()
    implicitHeight: Look.px(28)
    implicitWidth: Look.px(240)
    radius: Look.px(6)
    color: Look.sunken
    border.color: input.activeFocus ? Look.focus : Look.edge
    border.width: Look.px(input.activeFocus ? 2 : 1)
    TextInput {
        id: input
        anchors { fill: parent; leftMargin: Look.px(10); rightMargin: Look.px(10) }
        verticalAlignment: TextInput.AlignVCenter
        clip: true
        color: Look.text
        selectionColor: Look.control
        selectedTextColor: Look.ink
        font.pixelSize: Look.px(13)
        echoMode: me.secret ? TextInput.Password : TextInput.Normal
        activeFocusOnTab: true
        selectByMouse: true
        Accessible.role: Accessible.EditableText
        Accessible.name: me.hint
        onAccepted: me.entered()
        onTextEdited: me.edited()
    }
    Words { visible: !input.text; text: me.hint; dim: true; anchors { left: parent.left; right: parent.right; margins: Look.px(10); verticalCenter: parent.verticalCenter } }
}
