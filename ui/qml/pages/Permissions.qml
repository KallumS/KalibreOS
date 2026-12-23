import QtQuick
import Kalibre
import "../parts"

Page {
    id: me
    property var apps: []
    property var grants: ({})
    function load() { ask("apps", "list", {}, r => apps = r); ask("permit", "list", {}, r => grants = r) }
    Component.onCompleted: load()
    Connections { target: Bus; function onEvent(service) { if (service === "permit" || service === "apps") me.load() } }
    function name(p) { return p.startsWith("files:") ? p.slice(6) + " folder" : ({ microphone: "Microphone and inputs", camera: "Camera", network: "Network" })[p] || p }
    Hint { text: "An app starts with nothing but its own folder and the right to play sound. The rest it has to ask for. A change here is felt the next time the app opens." }
    Repeater {
        model: me.apps.filter(a => a.asks.length)
        Column {
            id: app
            required property var modelData
            width: me.width; spacing: Look.px(6)
            Part { text: app.modelData.name }
            Rows {
                Repeater {
                    model: app.modelData.asks
                    Row2 {
                        id: r
                        required property var modelData
                        readonly property string now: (me.grants[app.modelData.id] || {})[modelData.permission] || "ask"
                        width: parent.width; height: Look.px(50)
                        title: me.name(modelData.permission); under: modelData.reason || "The app doesn’t say why."
                        Repeater {
                            model: [["Ask", "ask"], ["Allow", "allow"], ["Don’t Allow", "deny"]]
                            Press { required property var modelData; label: modelData[0]; toggles: true; on: r.now === modelData[1]; onPressed: me.ask("permit", "set", { app: app.modelData.id, permission: r.modelData.permission, answer: modelData[1] }) }
                        }
                    }
                }
            }
        }
    }
}
