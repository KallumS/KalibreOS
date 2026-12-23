import QtQuick
import Kalibre

// Something wants to do something. Who, what, why; and no is as easy as yes.
Rectangle {
    id: me
    property var about: null
    property int waiting: 0
    signal answered(int id, string answer)
    readonly property string kind: about ? about.permission.split(":")[0] : ""
    readonly property string place: about ? about.permission.split(":")[1] || "" : ""
    readonly property string says: {
        if (!about) return ""
        const who = "“" + (about.name || about.app) + "”"
        switch (kind) {
        case "microphone": return who + " would like to hear your microphone and inputs"
        case "camera": return who + " would like to use your camera"
        case "network": return who + " would like to use the network"
        case "files": return who + " would like to use your " + place + " folder"
        case "control": return who + " would like to " + (about.reason || "do something")
        }
        return who + " would like something"
    }
    implicitHeight: col.implicitHeight + Look.px(40)
    radius: Look.px(12)
    color: Look.raised
    border.color: Look.rule
    Accessible.role: Accessible.Dialog
    Accessible.name: says
    onAboutChanged: if (about) no.forceActiveFocus()
    Column {
        id: col
        spacing: Look.px(12)
        anchors { left: parent.left; right: parent.right; top: parent.top; margins: Look.px(20) }
        Row {
            spacing: Look.px(14)
            width: parent.width
            Icon {
                size: Look.px(28)
                name: ({ microphone: "sound", camera: "film", network: "plug", files: "folder", control: "ai" })[me.kind] || "app"
            }
            Column {
                width: parent.width - Look.px(42)
                spacing: Look.px(6)
                Words { text: me.says; bold: true; points: 15; width: parent.width; wrapMode: Text.Wrap }
                Words {
                    visible: text
                    text: me.about ? (me.kind === "control" ? [me.about.detail, me.about.words ? "“" + me.about.words + "”" : ""].filter(w => w).join("\n") : (me.about.reason || "The app didn’t say why.")) : ""
                    color: Look.textOnRaised; width: parent.width; wrapMode: Text.Wrap; maximumLineCount: 5; elide: Text.ElideRight
                }
            }
        }
        Row {
            anchors.right: parent.right
            spacing: Look.px(8)
            Words { visible: me.waiting > 0; text: me.waiting + " more after this"; color: Look.textOnRaised; anchors.verticalCenter: parent.verticalCenter; rightPadding: Look.px(8) }
            Press { id: no; label: "Don’t Allow"; onPressed: me.answered(me.about.id, "deny") }
            Press { label: "Allow Once"; onPressed: me.answered(me.about.id, "allow_once") }
            Press { visible: !(me.about && me.about.once_only); label: "Allow"; onPressed: me.answered(me.about.id, "allow") }
        }
    }
}
