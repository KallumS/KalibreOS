import QtQuick
import Kalibre
import "../parts"

Page {
    id: me
    property var lines: []
    property string proof: ""
    function load() { ask("log", "list", { search: find.text, limit: 150 }, r => lines = r) }
    Component.onCompleted: load()
    Connections { target: Bus; function onEvent(service) { if (service === "log") soon.restart() } }
    Timer { id: soon; interval: 400; onTriggered: me.load() }
    readonly property var words: ({
        "log.started": "The activity log started", "app.opened": "Opened an app", "app.closed": "An app closed", "app.crashed": "An app closed unexpectedly", "app.added": "Added an app", "app.removed": "Removed an app",
        "permission.asked": "An app asked for something", "permission.set": "A permission was changed",
        "sound.connected": "Connected sound", "sound.disconnected": "Disconnected sound", "sound.buffer": "The buffer was changed", "sound.rate": "The sample rate was changed", "sound.measured": "Measured the delay", "sound.lock": "Recording Lock was changed", "ai.set": "AI Control was changed", "ai.used": "The AI did something", "ai.connected": "An AI connected",
        "system.updated": "Updated the system", "system.install_started": "Started installing on a drive", "system.installed": "Installed on a drive", "system.went_back": "Went back to the build before"
    })
    function say(l) { return words[l.what] || (l.what.charAt(0).toUpperCase() + l.what.slice(1)).replace(/[._]/g, " ") }
    function detail(d) { return !d ? "" : Object.keys(d).map(k => k.replace(/_/g, " ") + ": " + (typeof d[k] === "object" ? JSON.stringify(d[k]) : d[k])).join("  ·  ") }
    Hint { text: "What apps, the system and any AI did, newest first. Each line is sealed to the one before it, so a line can’t be changed or taken out without it showing." }
    Row {
        spacing: Look.px(8)
        Field { id: find; width: Look.px(280); hint: "Search"; onEdited: soon.restart() }
        Press { label: "Prove Nothing’s Changed"; onPressed: me.ask("log", "verify", {}, r => me.settings.say(r.whole ? { said: "All " + r.lines + " lines are as they were written." } : { wrong: "The log was changed at line " + r.broken_at + ". What’s after it can’t be trusted." })) }
    }
    Rows {
        Repeater {
            model: me.lines
            Row2 {
                required property var modelData
                width: parent.width; height: Look.px(46)
                title: me.say(modelData); under: me.detail(modelData.detail)
                icon: modelData.what.startsWith("ai.") ? "ai" : modelData.what.startsWith("app.") ? "app" : modelData.what.startsWith("sound.") ? "wave" : modelData.what.startsWith("permission.") ? "lock" : "list"
                side: Qt.formatDateTime(new Date(modelData.at), "d MMM, HH:mm:ss")
            }
        }
    }
    Hint { visible: me.lines.length === 0; text: "Nothing found." }
}
