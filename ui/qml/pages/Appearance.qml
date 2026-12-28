import QtQuick
import Kalibre
import "../parts"

// Every theme, and making one: while one's made, this window is the picture of it.
Page {
    id: me
    readonly property bool own: Look.theme >= Look.builtIn
    property bool sure: false // Delete asks once
    property int at: 0        // which of the parts is being picked
    readonly property var part: Look.parts[at] || { at: 0, name: "", tip: "", colour: "#808080", code: "" }
    // For the guide's pictures: {"page": "Appearance", "making": true}.
    Component.onCompleted: if (Desk.rendering && Desk.show && Desk.show.making) { Look.newTheme(); at = 5 }
    readonly property int using: Look.theme
    onUsingChanged: sure = false

    Column {
        visible: !Look.making; width: parent.width; spacing: me.spacing
        // First, or they'd be out of sight under every theme.
        Row {
            spacing: Look.px(8)
            Press { label: "New Theme…"; about: "Make a theme of your own, from the one in use"; onPressed: { me.at = 0; Look.newTheme() } }
            Press { label: "Edit…"; enabled: me.own; about: "Change this theme. Kalibre’s own can’t be changed"; onPressed: { me.at = 0; Look.editTheme() } }
            Press { visible: !me.sure; label: "Delete…"; enabled: me.own; about: "Delete this theme. Kalibre’s own can’t be deleted"; onPressed: me.sure = true }
            Press { visible: me.sure; label: "Delete “" + (Look.names[Look.theme] || "") + "”"; onPressed: { me.sure = false; const name = Look.names[Look.theme]; me.settings.say(Look.deleteTheme() ? { said: "Theme deleted: " + name + "." } : { wrong: "Theme not deleted: its file can’t be removed." }) } }
            Press { visible: me.sure; label: "Keep It"; onPressed: me.sure = false }
        }
        Part { visible: Look.names.length > Look.builtIn; text: "Your Themes"; topPadding: 0 }
        Flow {
            visible: Look.names.length > Look.builtIn; width: parent.width; spacing: Look.px(8)
            Repeater { model: Look.names.length - Look.builtIn; ThemeCard { required property int index; place: Look.builtIn + index; onTwice: Look.editTheme() } }
        }
        Part { text: Look.names.length > Look.builtIn ? "Kalibre’s Themes" : "Theme"; topPadding: 0 }
        Flow {
            width: parent.width; spacing: Look.px(8)
            Repeater { model: Look.builtIn; ThemeCard { required property int index; place: index } }
        }
        Hint { text: "Every theme keeps every word readable. Apps are told whether it’s light or dark from when they’re next opened; Kalibre’s own theme is in its View menu, and a theme made in one can be used in the other." }
        Part { text: "Text Size" }
        Tabs { value: Look.size; choices: Look.sizes.map(s => ({ label: s + "%", value: s })); onChosen: v => Look.size = v }
        Switch { width: parent.width; label: "Fade between states"; about: "Switch it off and everything changes at once."; on: Look.fades; onFlipped: v => Look.fades = v }
    }

    Column {
        visible: Look.making; width: parent.width; spacing: me.spacing
        Row {
            spacing: Look.px(10)
            Words { text: "Name"; bold: true; anchors.verticalCenter: parent.verticalCenter }
            Field {
                id: name
                width: Look.px(300); hint: "Theme name"; input.maximumLength: 40
                onEdited: Look.makingName = text
                Connections { target: Look; function onMakingChanged() { if (!name.input.activeFocus) name.text = Look.makingName } }
                Component.onCompleted: text = Look.makingName
            }
        }
        Row {
            width: parent.width; spacing: Look.px(20)
            Column {
                id: list
                width: Look.px(220); spacing: Look.px(2)
                Repeater {
                    model: 11
                    Rectangle {
                        id: one
                        required property int index
                        readonly property var part: Look.parts[index] || { name: "", tip: "", colour: "#808080" }
                        width: list.width; height: Look.px(32); radius: Look.px(5)
                        color: me.at === index ? Look.rule : over.hovered ? Look.raised : "transparent"
                        activeFocusOnTab: true
                        Accessible.role: Accessible.RadioButton
                        Accessible.name: part.name
                        Accessible.description: part.tip
                        Accessible.checked: me.at === index
                        Accessible.onPressAction: me.at = index
                        Keys.onSpacePressed: me.at = index
                        Keys.onReturnPressed: me.at = index
                        Rectangle { x: Look.px(10); width: Look.px(30); height: Look.px(18); radius: Look.px(4); anchors.verticalCenter: parent.verticalCenter; color: one.part.colour; border.color: Look.edge }
                        Words { text: one.part.name; bold: me.at === one.index; anchors { left: parent.left; leftMargin: Look.px(50); right: parent.right; verticalCenter: parent.verticalCenter } }
                        HoverHandler { id: over }
                        Tap { onTapped: me.at = one.index }
                        Rectangle { anchors.fill: parent; radius: parent.radius; color: "transparent"; border { color: Look.focus; width: Look.px(2) } visible: one.activeFocus }
                    }
                }
            }
            Column {
                width: parent.width - list.width - parent.spacing; spacing: Look.px(10)
                Words { text: me.part.name; bold: true }
                Hint { text: me.part.tip }
                Hue { width: parent.width; colour: me.part.colour; onPicked: c => Look.pick(me.part.at, c) }
                Row {
                    spacing: Look.px(10)
                    Words { text: "Code"; dim: true; anchors.verticalCenter: parent.verticalCenter }
                    Field {
                        id: code
                        width: Look.px(110); hint: "Colour code"; input.maximumLength: 7
                        readonly property string now: me.part.code
                        onNowChanged: text = now
                        Component.onCompleted: text = now
                        onEntered: { if (!Look.pickCode(me.part.at, text)) text = now }
                        input.onActiveFocusChanged: if (!input.activeFocus && !Look.pickCode(me.part.at, text)) text = now
                    }
                }
            }
        }
        Hint { text: "This window shows it as you pick; everything else follows when it’s saved. Shades move a little where words would be hard to read." }
        Row {
            spacing: Look.px(8)
            Press { label: "Save"; onPressed: { const ok = Look.saveTheme(); me.settings.say(ok ? { said: "Theme saved: " + Look.names[Look.theme] + "." } : { wrong: "Theme not saved: its folder can’t be written to." }) } }
            Press { label: "Cancel"; onPressed: Look.cancelTheme() }
        }
    }
}
