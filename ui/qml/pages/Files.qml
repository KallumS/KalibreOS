import QtQuick
import Kalibre
import "../parts"

Page {
    id: me
    property var st: ({})
    property var kinds: []
    function load() { ask("index", "status", {}, r => st = r); ask("index", "kinds", {}, r => kinds = r) }
    Component.onCompleted: load()
    Hint { text: "KalibreOS listens to, looks at and reads what’s in your folders, so it can tell a drum loop from a bass line and an invoice from a contract, and what goes with what. It all happens on this computer, behind walls with no network. Your files are never changed." }
    Rectangle {
        width: parent.width; height: Look.px(64); radius: Look.px(6); color: Look.sunken
        Row {
            anchors { fill: parent; leftMargin: Look.px(16) }
            Repeater {
                model: [["Files", me.st.files], ["Kinds", me.kinds.length], ["Connections", me.st.ties]]
                Column { required property var modelData; width: Look.px(130); anchors.verticalCenter: parent.verticalCenter
                    Words { text: modelData[0]; dim: true; points: 11 }
                    Words { text: modelData[1] || 0; bold: true; points: 16 } }
            }
        }
    }
    Press { label: "Look Again"; onPressed: me.ask("index", "scan", {}, r => { me.load(); me.settings.say({ said: r.looked ? r.looked + (r.looked === 1 ? " file was" : " files were") + " new or changed." : "Nothing had changed." }) }) }
    Hint { text: "New and changed files are noticed by themselves. If one is called the wrong thing, open it in the Explorer and correct it: it’s remembered." }
}
