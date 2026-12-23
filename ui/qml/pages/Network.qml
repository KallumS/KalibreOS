import QtQuick
import Kalibre
import "../parts"

Page {
    id: me
    property var n: null
    property string asking: ""
    property string joining: ""
    function load() { ask("system", "networks", {}, r => n = r) }
    function join(name, password) { joining = name; asking = ""; Bus.call("system", "join", { name: name, password: password }, (r, wrong) => { joining = ""; settings.say(wrong !== undefined ? { wrong: wrong } : { said: "Connected to “" + name + "”." }); load() }) }
    Component.onCompleted: load()
    Timer { interval: 10000; running: !me.asking && !me.joining; repeat: true; onTriggered: me.load() }

    Hint { text: !me.n ? "Looking…" : me.n.wired ? "Connected by cable." : me.n.wifi ? "Choose a network. KalibreOS remembers it." : "No network was found. Plug in a cable, or a Wi-Fi adapter." }
    Rows {
        Repeater {
            model: me.n ? me.n.found : []
            Column {
                required property var modelData
                width: parent.width
                Row2 {
                    width: parent.width; height: Look.px(46)
                    title: modelData.name
                    under: me.joining === modelData.name ? "Connecting…" : (modelData.locked ? "With a password" : "Open: anyone near can see what isn’t encrypted") + "  ·  " + (modelData.strength > 65 ? "Strong" : modelData.strength > 35 ? "Fair" : "Weak")
                    icon: "globe"; on: modelData.on
                    Press { visible: !modelData.on; label: modelData.locked ? "Connect…" : "Connect"; onPressed: modelData.locked ? me.asking = modelData.name : me.join(modelData.name, "") }
                    Press { visible: modelData.on; label: "Forget"; onPressed: me.ask("system", "leave", { name: modelData.name }, () => me.load()) }
                }
                Row {
                    visible: me.asking === modelData.name
                    x: Look.px(38); spacing: Look.px(8); bottomPadding: Look.px(10)
                    Field { id: pw; width: Look.px(260); hint: "Password, or blank if it’s known"; secret: true; onVisibleChanged: if (visible) input.forceActiveFocus(); onEntered: me.join(modelData.name, text) }
                    Press { label: "Connect"; onPressed: me.join(modelData.name, pw.text) }
                    Press { label: "Cancel"; onPressed: me.asking = "" }
                }
            }
        }
    }
}
