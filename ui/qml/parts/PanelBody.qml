import QtQuick
import Kalibre

// What opens beside the bar.
Rectangle {
    id: me
    property var desk
    color: Look.ground
    Rectangle { anchors { right: parent.right; top: parent.top; bottom: parent.bottom } width: 1; color: Look.rule }
    Keys.onEscapePressed: desk.open = ""
    focus: true

    component Head: Words { bold: true; points: 17; bottomPadding: Look.px(4) }

    Loader {
        anchors { fill: parent; margins: Look.px(16) }
        sourceComponent: ({ system: system, sound: sound, ai: ai, apps: apps })[me.desk.open] || null
    }

    Component {
        id: system
        Column {
            id: sys
            spacing: Look.px(10)
            property string sure: ""
            Head { text: "KalibreOS" }
            Words { dim: true; width: parent.width; wrapMode: Text.Wrap
                text: (me.desk.about.build ? "Build " + me.desk.about.build : "Build 0, made on a computer of its own") + (me.desk.about.portable ? "\nRunning from a thumb stick or an unencrypted drive" : "\nOn this computer’s own encrypted drive") }
            Words { visible: !!me.desk.progress; text: me.desk.progress ? me.desk.progress.say + "… " + Math.round(me.desk.progress.part * 100) + "%" : "" }
            Line {}
            Flow {
                width: parent.width; spacing: Look.px(8)
                Press { label: "Updates…"; onPressed: { Desk.settings("Updates"); me.desk.open = "" } }
                Press { visible: !!me.desk.about.portable; label: "Install on a Drive…"; onPressed: { Desk.settings("Install"); me.desk.open = "" } }
                Press { label: "Activity…"; onPressed: { Desk.settings("Activity"); me.desk.open = "" } }
            }
            Line {}
            Flow {
                visible: !sys.sure
                width: parent.width; spacing: Look.px(8)
                Press { label: "Lock"; onPressed: { me.desk.open = ""; Desk.lock() } }
                Press { label: "Sleep"; onPressed: { me.desk.open = ""; me.desk.ask("system", "sleep", {}) } }
                Press { label: "Restart…"; onPressed: sys.sure = "restart" }
                Press { label: "Turn Off…"; onPressed: sys.sure = "turn_off" }
            }
            Words { visible: sys.sure; width: parent.width; wrapMode: Text.Wrap; text: "Open apps will be closed. Save your work first." }
            Row {
                visible: sys.sure; spacing: Look.px(8)
                Press { label: "Cancel"; onPressed: sys.sure = "" }
                Press { label: sys.sure === "restart" ? "Restart" : "Turn Off"; onPressed: me.desk.ask("system", sys.sure, {}) }
            }
        }
    }

    Component {
        id: sound
        Column {
            spacing: Look.px(10)
            readonly property var s: me.desk.sound
            readonly property var outs: (s.nodes || []).filter(n => n.kind === "output" || n.kind === "both")
            readonly property var playing: (s.nodes || []).filter(n => n.kind === "playing")
            Head { text: "Sound" }
            Rectangle {
                width: parent.width; height: Look.px(64); radius: Look.px(6); color: Look.sunken
                Row {
                    anchors { fill: parent; leftMargin: Look.px(12) }
                    component Read: Column {
                        property string label
                        property string value
                        width: Look.px(82); anchors.verticalCenter: parent.verticalCenter
                        Words { text: parent.label; dim: true; points: 11 }
                        Words { text: parent.value; bold: true; points: 16 }
                    }
                    Read { label: "Buffer"; value: s.buffer || "—" }
                    Read { label: "One Buffer"; value: s.buffer_ms !== undefined ? s.buffer_ms.toFixed(1) + " ms" : "—" }
                    Read { label: "Load"; value: Math.round((s.load || 0) * 100) + "%" }
                    Read { label: "Late"; value: s.late || 0 }
                }
            }
            Words { visible: !!s.differs; width: parent.width; wrapMode: Text.Wrap; color: Look.warnText; text: s.differs || "" }
            Switch { width: parent.width; on: !!s.locked; label: "Recording Lock"; about: "Keeps the buffer and rate as they are during a take."; onFlipped: v => me.desk.ask("audio", "set_lock", { on: v }) }
            Part { text: "Buffer" }
            Tabs {
                width: parent.width; enabled: !s.locked; opacity: enabled ? 1 : 0.45
                value: s.auto ? 0 : s.buffer
                choices: [{ label: "Automatic", value: 0 }].concat((s.sizes || []).map(n => ({ label: String(n), value: n })))
                onChosen: v => me.desk.ask("audio", "set_buffer", v ? { size: v } : { auto: true })
            }
            Part { text: "Output" }
            Repeater {
                model: outs
                Column {
                    required property var modelData
                    width: parent.width; spacing: Look.px(6)
                    Press { width: parent.width; label: modelData.title; toggles: true; on: modelData.default; onPressed: me.desk.ask("audio", "set_default", { id: modelData.id }) }
                    Row {
                        visible: modelData.default; width: parent.width; spacing: Look.px(10)
                        Level { width: parent.width - mute.width - Look.px(10); value: modelData.volume || 0; about: modelData.title + " volume"; onMoved: v => me.desk.ask("audio", "set_volume", { id: modelData.id, volume: v }) }
                        Press { id: mute; label: "Mute"; toggles: true; on: !!modelData.mute; onPressed: me.desk.ask("audio", "set_mute", { id: modelData.id, mute: !modelData.mute }) }
                    }
                }
            }
            Words { visible: outs.length === 0; dim: true; width: parent.width; wrapMode: Text.Wrap; text: "No sound device is connected. Plug one in: it’s ready as soon as it is." }
            Part { visible: playing.length > 0; text: "Playing" }
            Repeater {
                model: playing
                Column {
                    required property var modelData
                    width: parent.width
                    Words { text: modelData.title; width: parent.width }
                    Level { width: parent.width; value: modelData.volume || 0; about: modelData.title + " volume"; onMoved: v => me.desk.ask("audio", "set_volume", { id: modelData.id, volume: v }) }
                }
            }
            Line {}
            Press { label: "Connections…"; onPressed: { Desk.settings("Connections"); me.desk.open = "" } }
        }
    }

    Component {
        id: ai
        Column {
            spacing: Look.px(12)
            readonly property var a: me.desk.ai
            Head { text: "AI Control" }
            Switch {
                width: parent.width; on: !!a.on; label: "Let an AI use this computer"
                about: "An AI you connect can open apps, find files, connect sound and use the screen. Everything it does is in Activity, as its own."
                onFlipped: v => me.desk.ask("mcp", "set", { on: v })
            }
            Switch {
                visible: !!a.on; width: parent.width; on: a.ask !== false; label: "Ask me before each change"
                about: "It can always look at what isn’t private: apps, file names, sound. Anything else is a question at the top of the screen."
                onFlipped: v => me.desk.ask("mcp", "set", { ask: v })
            }
            Rectangle {
                visible: !!a.on; width: parent.width; height: Look.px(60); radius: Look.px(6); color: Look.sunken
                Column {
                    anchors { left: parent.left; right: parent.right; margins: Look.px(12); verticalCenter: parent.verticalCenter }
                    Words { text: a.agent || "Nothing connected yet"; bold: true; width: parent.width }
                    Words { dim: true; points: 12; width: parent.width; text: a.doing ? "Now: " + a.doing : a.used ? a.used + " things done since you switched it on" : "Connect one with the address below" }
                }
            }
            Press { visible: !!a.on; label: "Stop"; icon: "stop"; onPressed: me.desk.ask("mcp", "set", { on: false }) }
            Line { visible: !!a.on }
            Words { visible: !!a.on; dim: true; width: parent.width; wrapMode: Text.Wrap; text: "Address\n" + (a.address || "") + "\n\nThe key, and how to connect Claude, are in Settings." }
            Press { visible: !!a.on; label: "Connect an AI…"; onPressed: { Desk.settings("AI Control"); me.desk.open = "" } }
        }
    }

    Component {
        id: apps
        Item {
            readonly property var found: me.desk.apps.filter(a => !find.text || (a.name + " " + a.about).toLowerCase().indexOf(find.text.toLowerCase()) >= 0)
            Column {
                id: top
                width: parent.width; spacing: Look.px(10)
                Item {
                    width: parent.width; height: Look.px(28)
                    Head { text: "Apps"; anchors.verticalCenter: parent.verticalCenter }
                    Press { anchors.right: parent.right; label: "Add an App…"; onPressed: { Desk.settings("Apps"); me.desk.open = "" } }
                }
                Field { id: find; width: parent.width; hint: "Search"; onEntered: if (found.length) me.desk.openApp(found[0]); Component.onCompleted: input.forceActiveFocus() }
            }
            Rectangle {
                anchors { top: top.bottom; topMargin: Look.px(10); bottom: parent.bottom; left: parent.left; right: parent.right }
                color: Look.sunken; radius: Look.px(6)
                ListView {
                    id: rows
                    anchors.fill: parent; anchors.margins: Look.px(4)
                    clip: true
                    model: found
                    delegate: Row2 {
                        required property var modelData
                        width: rows.width
                        title: modelData.name
                        under: modelData.about
                        side: modelData.running ? "Running" : ({ web: "Web", windows: "Windows", linux: "Linux", flatpak: "Linux", container: "Container" })[modelData.kind] || ""
                        icon: modelData.icon || "app"
                        onPressed: me.desk.openApp(modelData)
                    }
                }
                Scroll { of: rows }
            }
        }
    }
}
