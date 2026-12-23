import QtQuick
import Kalibre
import "../parts"

// The patchbay. Choose what makes sound at the left; what it goes to lights at
// the right, and pressing there joins or parts them.
Page {
    id: me
    property var s: ({ nodes: [], links: [] })
    property string from: ""
    property bool midi: false
    readonly property var links: s.links || []
    Component.onCompleted: ask("audio", "state", {}, r => { s = r; if (!from && links.length) from = links[0][0] })
    Connections { target: Bus; function onEvent(service, what, p) { if (service === "audio" && what === "changed") me.s = p } }
    function joined(to) { return links.some(l => l[0] === from && l[1] === to) }
    function tidy(t) { return t.replace(/^(capture|playback|input|output|monitor)_/, "").replace(/_/g, " ").replace("FL", "Left").replace("FR", "Right").replace("MONO", "Mono") }

    Hint { text: "Any app’s sound can go to any other’s, in time to the sample, with nothing added to the delay. Connections are remembered, and made again when both ends are back." }
    Tabs { value: me.midi; choices: [{ label: "Sound", value: false }, { label: "MIDI", value: true }]; onChosen: v => { me.midi = v; me.from = "" } }

    component Side: Column {
        id: sd
        property bool gives
        property string heading
        width: (me.width - Look.px(16)) / 2; spacing: Look.px(8)
        readonly property var shown: me.s.nodes.map(n => ({ title: n.title, kind: n.kind, ports: (gives ? n.outputs : n.inputs).filter(p => p.midi === me.midi) }))
            .filter(n => n.ports.length && !(!gives && n.kind === "input"))
        Words { text: sd.heading; bold: true; points: 14 }
        Repeater {
            model: sd.shown
            Rectangle {
                required property var modelData
                width: sd.width; height: c.height + Look.px(20); radius: Look.px(6); color: Look.sunken
                Column {
                    id: c
                    x: Look.px(12); y: Look.px(10); width: parent.width - Look.px(24); spacing: Look.px(8)
                    Words { text: modelData.title; width: parent.width }
                    Flow {
                        width: parent.width; spacing: Look.px(6)
                        Repeater {
                            model: modelData.ports
                            Press {
                                required property var modelData
                                readonly property int joins: me.links.filter(l => l[0] === modelData.port).length
                                label: me.tidy(modelData.title) + (sd.gives && joins ? " · " + joins : "")
                                toggles: true
                                enabled: sd.gives || me.from !== ""
                                on: sd.gives ? me.from === modelData.port : me.joined(modelData.port)
                                onPressed: sd.gives ? me.from = modelData.port : me.ask("audio", me.joined(modelData.port) ? "disconnect" : "connect", { from: me.from, to: modelData.port })
                            }
                        }
                    }
                }
            }
        }
        Hint { visible: sd.shown.length === 0; width: sd.width; text: me.midi ? "No MIDI " + (sd.gives ? "keyboard or app is sending." : "device or app is listening.") : "Nothing is connected or open." }
    }
    Row { spacing: Look.px(16); Side { gives: true; heading: "From" } Side { gives: false; heading: "To" } }
}
