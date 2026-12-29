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
        text: (me.s.buffer ? "Now " + me.s.buffer + " samples: " + me.s.buffer_ms.toFixed(1) + " ms of sound at a time. The delay you hear is longer, as your interface and its cable add their own. " : "")
              + (me.s.late ? me.s.late + " blocks have come late since this computer started. " : "")
              + "Automatic starts at 64 and goes up only when this computer can’t keep up. Smaller is quicker to answer; larger is safer with many plug-ins."
    }
    Part { text: "Rate" }
    Tabs { width: parent.width; enabled: !me.s.locked; opacity: enabled ? 1 : 0.45; value: me.s.rate; choices: (me.s.rates || [44100, 48000, 88200, 96000, 192000]).map(r => ({ label: r / 1000 + " kHz", value: r })); onChosen: v => me.ask("audio", "set_rate", { rate: v }) }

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
