import QtQuick
import Kalibre
import "../parts"

Page {
    id: me
    property var s: ({ nodes: [], sizes: [] })
    readonly property var outs: s.nodes.filter(n => n.kind === "output" || n.kind === "both")
    readonly property var ins: s.nodes.filter(n => n.kind === "input" || n.kind === "both")
    Component.onCompleted: ask("audio", "state", {}, r => s = r)
    Connections { target: Bus; function onEvent(service, what, p) { if (service === "audio" && what === "changed") me.s = p } }

    Hint { text: "Every app shares the same sound engine, so there’s nothing to set up in each one. A device is ready as soon as it’s plugged in." }
    // What was asked for, and what the engine is doing, when they aren't the same.
    Words { visible: !!me.s.differs; width: parent.width; wrapMode: Text.Wrap; color: Look.warnText; text: me.s.differs || "" }
    Switch {
        width: parent.width; on: !!me.s.locked; label: "Recording Lock"
        about: "Keeps the buffer and rate as they are. Changing either restarts your interface, which would leave a gap in a take. While it’s on, the buffer can’t grow if this computer struggles, so choose one with room to spare first."
        onFlipped: v => me.ask("audio", "set_lock", { on: v })
    }
    Part { text: "Buffer" }
    Tabs {
        width: parent.width; enabled: !me.s.locked; opacity: enabled ? 1 : 0.45
        value: me.s.auto ? 0 : me.s.buffer
        choices: [{ label: "Automatic", value: 0 }].concat((me.s.sizes || []).map(n => ({ label: String(n), value: n })))
        onChosen: v => me.ask("audio", "set_buffer", v ? { size: v } : { auto: true })
    }
    Hint {
        text: (me.s.buffer ? "Now " + me.s.buffer + " samples: " + me.s.buffer_ms.toFixed(1) + " ms of sound at a time. The delay you hear is longer: it can be measured below. " : "")
              + (me.s.late ? me.s.late + " blocks have come late since this computer started. " : "")
              + "Automatic starts at 64 and goes up only when this computer can’t keep up. Smaller is quicker to answer; larger is safer with many plug-ins."
    }
    Part { text: "Rate" }
    Tabs { width: parent.width; enabled: !me.s.locked; opacity: enabled ? 1 : 0.45; value: me.s.rate; choices: (me.s.rates || [44100, 48000, 88200, 96000, 192000]).map(r => ({ label: r / 1000 + " kHz", value: r })); onChosen: v => me.ask("audio", "set_rate", { rate: v }) }

    // The real delay, by a cable from an output to an input.
    readonly property var from: (outs.find(n => n.default) || { inputs: [] }).inputs.filter(p => !p.midi)
    readonly property var back: (ins.find(n => n.default) || { outputs: [] }).outputs.filter(p => !p.midi)
    property string outPort: ""
    property string inPort: ""
    readonly property string useOut: (from.find(p => p.port === outPort) || from[0] || { port: "" }).port
    readonly property string useIn: (back.find(p => p.port === inPort) || back[0] || { port: "" }).port
    // As it's written on an interface, not as the engine has it.
    function plain(port) { return port.replace(/^playback_/, "Output ").replace(/^capture_/, "Input ").replace(/ FL$/, " Left").replace(/ FR$/, " Right") }
    Part { text: "Delay" }
    Words {
        width: parent.width; wrapMode: Text.Wrap
        text: me.s.measuring ? "Measuring. This takes about five seconds…"
            : me.s.measured ? me.s.measured.ms.toFixed(1) + " ms, in and out through " + me.s.measured.device + ". Measured at this buffer and rate."
            : "Not measured yet at this buffer and rate."
    }
    Hint { text: "To measure it, join an output of your interface to an input with a cable. First turn your speakers and headphones right down, switch off direct monitoring and phantom power (48V) on the interface, and close other music apps. You may hear five short bursts of hiss." }
    Hint { visible: me.from.length > 1; text: "The cable goes from" }
    Tabs { visible: me.from.length > 1; width: parent.width; value: me.useOut; choices: me.from.map(p => ({ label: me.plain(p.title), value: p.port })); onChosen: v => me.outPort = v }
    Hint { visible: me.back.length > 1; text: "to" }
    Tabs { visible: me.back.length > 1; width: parent.width; value: me.useIn; choices: me.back.map(p => ({ label: me.plain(p.title), value: p.port })); onChosen: v => me.inPort = v }
    Press { label: "Measure the Delay"; enabled: !me.s.measuring && !me.s.locked && me.useOut !== "" && me.useIn !== ""; onPressed: me.ask("audio", "measure", { out: me.useOut, "in": me.useIn }) }

    component Devices: Rows {
        property var of: []
        Repeater {
            model: of
            Row2 {
                required property var modelData
                width: parent.width; height: Look.px(50)
                title: modelData.title; under: modelData.default ? "Used unless an app chooses another" : ""
                icon: modelData.kind === "input" ? "mic" : "sound"
                on: modelData.default
                onPressed: if (!modelData.default) me.ask("audio", "set_default", { id: modelData.id })
                Level { width: Look.px(170); value: modelData.volume || 0; about: modelData.title + " volume"; anchors.verticalCenter: parent.verticalCenter; onMoved: v => me.ask("audio", "set_volume", { id: modelData.id, volume: v }) }
                Press { label: "Mute"; toggles: true; on: !!modelData.mute; onPressed: me.ask("audio", "set_mute", { id: modelData.id, mute: !modelData.mute }) }
            }
        }
    }
    Part { text: "Outputs" }
    Devices { of: me.outs }
    Hint { visible: me.outs.length === 0; text: "No output is connected." }
    Part { text: "Inputs" }
    Devices { of: me.ins }
    Hint { visible: me.ins.length === 0; text: "No input is connected." }
}
