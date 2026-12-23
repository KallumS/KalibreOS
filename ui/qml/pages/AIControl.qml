import QtQuick
import Kalibre
import "../parts"

Page {
    id: me
    property var a: ({})
    property bool shown: false
    function load() { ask("mcp", "state", {}, r => a = r) }
    Component.onCompleted: load()
    Connections { target: Bus; function onEvent(service) { if (service === "mcp") me.load() } }
    Switch { width: parent.width; on: !!me.a.on; label: "Let an AI use this computer"; about: "An AI you connect can open apps, find files, connect sound and use the screen. Everything it does is in Activity, as its own."; onFlipped: v => me.ask("mcp", "set", { on: v }) }
    Switch { width: parent.width; on: me.a.ask !== false; label: "Ask me before each change"; about: "It can always look at what isn’t private: apps, file names, sound. Anything else is a question at the top of the screen."; onFlipped: v => me.ask("mcp", "set", { ask: v }) }
    Line {}
    Part { text: "Connect an AI" }
    Hint { text: "Any AI that speaks MCP can connect from this computer. Claude Code does with this, typed in a terminal here:" }
    Rectangle {
        width: parent.width; height: t.implicitHeight + Look.px(24); radius: Look.px(6); color: Look.sunken
        TextEdit {
            id: t
            anchors { fill: parent; margins: Look.px(12) }
            readOnly: true; selectByMouse: true; wrapMode: Text.WrapAnywhere; color: Look.text; selectionColor: Look.control; selectedTextColor: Look.ink
            font { family: "monospace"; pixelSize: Look.px(12.5) }
            text: "claude mcp add --transport http kalibre " + (me.a.address || "") + " --header \"Authorization: Bearer " + (me.shown ? me.a.key : "••••••••") + "\""
        }
    }
    Row {
        spacing: Look.px(8)
        Press { label: me.shown ? "Hide the Key" : "Show the Key"; onPressed: me.shown = !me.shown }
        Press { label: "Copy"; onPressed: { const was = me.shown; me.shown = true; t.selectAll(); t.copy(); t.deselect(); me.shown = was; me.settings.say({ said: "Copied, with the key in it." }) } }
        Press { label: "Change the Key"; onPressed: me.ask("mcp", "set", { new_key: true }, () => me.settings.say({ said: "The key was changed. An AI using the old one has to be connected again." })) }
    }
    Hint { text: "Anyone with the key can do what you let an AI do, from this computer. An AI app that starts its own connections can use the command kos-mcp --stdio instead, which needs no key." }
}
