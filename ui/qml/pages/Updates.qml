import QtQuick
import Kalibre
import "../parts"

Page {
    id: me
    property var about: ({})
    property var found: null
    property string state_: ""
    property var progress: null
    Component.onCompleted: ask("system", "about", {}, r => about = r)
    Connections { target: Bus; function onEvent(service, what, p) { if (service === "system" && what === "progress") me.progress = p.part < 1 ? p : null } }
    Words { text: me.about.build ? "Build " + me.about.build : "Not a released build"; bold: true; points: 16 }
    Hint { text: "Linux " + (me.about.kernel || "") + (me.about.chip ? ", with a security chip" : ", with no security chip") }
    Row {
        spacing: Look.px(8)
        Press { label: "Check for Updates"; enabled: !me.progress && me.state_ !== "looking"; onPressed: { me.state_ = "looking"; Bus.call("system", "check", {}, (r, wrong) => { me.state_ = ""; if (wrong !== undefined) me.settings.say({ wrong: wrong }); else { me.found = r; if (r.build <= me.about.build) me.settings.say({ said: "This is the newest build." }) } }) } }
        Press { visible: !!me.found && me.found.build > (me.about.build || 0); label: "Update to Build " + (me.found ? me.found.build : ""); enabled: !me.progress; onPressed: me.ask("system", "update", {}, () => { me.state_ = "ready" }) }
        Press { visible: me.state_ === "ready"; label: "Restart Now"; onPressed: me.ask("system", "restart", {}) }
    }
    Words { visible: !!me.progress; text: me.progress ? me.progress.say + "… " + Math.round(me.progress.part * 100) + "%" : "" }
    Hint { visible: me.state_ === "ready"; text: "The update is in and starts the next time the computer does. Carry on until then." }
    Hint { visible: !!me.found && !!me.found.notes && me.found.build > (me.about.build || 0); text: me.found ? me.found.notes || "" : "" }
    Line {}
    Part { text: "Go Back" }
    Hint { text: "The build before is kept whole. If an update doesn’t start, the computer goes back to it by itself. If it starts and you’d still rather have the old one, go back here; your files aren’t touched." }
    Press { label: "Go Back to the Build Before"; enabled: !me.progress; onPressed: me.ask("system", "go_back", {}, () => { me.state_ = "ready" }) }
    Line {}
    Hint { text: "Every update is signed, and proved to be from KalibreOS’s maker before any of it is used. One that isn’t, or that’s older than what you have, is refused." }
}
