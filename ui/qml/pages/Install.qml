import QtQuick
import Kalibre
import "../parts"

Page {
    id: me
    property var drives: null
    property string drive: ""
    property var chosen: (drives || []).find(d => d.id === drive && !d.in_use)
    property bool sure: false
    property bool changed: false // the drives did, while it was being asked
    property string seen: ""
    property var progress: null
    property bool done: false
    function load() { ask("system", "drives", {}, r => take(r)) }
    // A drive came or went: what was about to be erased has to be chosen again.
    function take(r) {
        const now = JSON.stringify(r)
        if (now === seen) return
        seen = now
        drives = r
        if (sure) { sure = false; changed = true; drive = "" }
        if (!chosen) drive = ""
        // For looking at the last question: {"page": "Install", "sure": true}.
        if (Desk.rendering && Desk.show && Desk.show.sure && r.length) { drive = r[0].id; sure = true }
    }
    Timer { interval: 2000; repeat: true; running: !me.progress && !me.done; onTriggered: Bus.call("system", "drives", {}, r => { if (r && !me.progress) me.take(r) }) }
    function size(n) { return n >= 1e12 ? (n / 1e12).toFixed(1) + " TB" : Math.round(n / 1e9) + " GB" }
    Component.onCompleted: load()
    Connections { target: Bus; function onEvent(service, what, p) { if (service === "system" && what === "progress") me.progress = p.part < 1 ? p : null } }
    Hint { text: "Puts KalibreOS on a drive inside or plugged into this computer, encrypted. It’s the same system you’re using now. This thumb stick stays as it is." }
    Part { text: "Drive" }
    Rows {
        Repeater {
            model: me.drives || []
            Row2 { required property var modelData; width: parent.width; height: Look.px(50); icon: "drive"; title: modelData.name; side: me.size(modelData.size); enabled: !modelData.in_use
                under: modelData.in_use ? "In use, so it can’t be erased. Restart the computer to free it." : (modelData.removable ? "Plugged in" : "Inside this computer") + (modelData.holds.length ? "  ·  Holds " + modelData.holds.join(", ") : "")
                on: me.drive === modelData.id; onPressed: { me.drive = modelData.id; me.sure = false; me.changed = false } }
        }
    }
    Hint { visible: !!me.drives && me.drives.length === 0; text: "No drive to install on was found. It needs 16 GB or more, and can’t be the one you’re running from." }
    Press { label: "Look Again"; onPressed: me.load() }
    Part { text: "You" }
    Field { id: name; width: Look.px(320); hint: "Your name" }
    Field { id: pw; width: Look.px(320); hint: "Password, 8 characters or more"; secret: true }
    Field { id: again; width: Look.px(320); hint: "The password again"; secret: true }
    Hint { text: "The password unlocks the drive and the screen. If this computer has a security chip, the chip unlocks the drive when nothing’s been tampered with. There’s no way in without one or the other: keep the password somewhere safe." }
    Words { visible: me.changed; width: parent.width; wrapMode: Text.Wrap; color: Look.warnText; text: "A drive was plugged in or taken out, so nothing was erased. Choose the drive again." }
    // Why it can't be pressed yet.
    Hint {
        visible: text !== "" && !me.sure && !me.progress && !me.done
        text: pw.text.length > 0 && pw.text.length < 8 && !pw.input.activeFocus ? "The password is too short. Use 8 characters or more."
            : again.text.length >= pw.text.length && again.text !== "" && again.text !== pw.text ? "The two passwords aren’t the same. Type them again."
            : pw.text.length >= 8 && again.text === pw.text ? (me.drive === "" ? "Choose a drive to go on." : name.text === "" ? "Type your name to go on." : "") : ""
    }
    Press {
        visible: !me.sure && !me.progress && !me.done
        label: "Install…"; enabled: me.drive !== "" && name.text !== "" && pw.text.length >= 8 && pw.text === again.text
        onPressed: { me.changed = false; me.sure = true }
    }
    Words { visible: me.sure; width: parent.width; wrapMode: Text.Wrap; color: Look.warnText; text: me.chosen ? "Everything on this drive will be erased. This can’t be undone." : "" }
    Rows {
        visible: me.sure
        Row2 { width: parent.width; height: Look.px(50); icon: "drive"; title: me.chosen ? me.chosen.name : ""; side: me.chosen ? me.size(me.chosen.size) : ""
            under: me.chosen ? (me.chosen.serial ? "Serial number " + me.chosen.serial : "It gives no serial number") + "  ·  " + (me.chosen.removable ? "Plugged in" : "Inside this computer") : "" }
    }
    Row {
        visible: me.sure; spacing: Look.px(8)
        Press { label: "Cancel"; onPressed: me.sure = false }
        Press { label: "Erase and Install"; onPressed: { me.sure = false; me.ask("system", "install", { drive: me.drive, name: name.text, password: pw.text }, r => { me.done = true; pw.text = ""; again.text = ""; me.settings.say({ said: "KalibreOS is installed. Turn the computer off, take the stick out, and turn it on." }) }) } }
    }
    Words { visible: !!me.progress; text: me.progress ? me.progress.say + "… " + Math.round(me.progress.part * 100) + "%" : "" }
}
