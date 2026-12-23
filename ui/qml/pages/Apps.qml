import QtQuick
import Kalibre
import "../parts"

Page {
    id: me
    property var apps: []
    property var plugins: []
    property string sure: ""
    readonly property var kinds: ({ native: "Part of KalibreOS", linux: "Linux app", windows: "Windows app", web: "Web app", flatpak: "Linux app, from Flathub", container: "Development container" })
    function load() { ask("apps", "list", {}, r => apps = r); ask("apps", "plugins", {}, r => plugins = r) }
    property bool busy: false
    function add() {
        if (!what.text || busy) return
        busy = true; settings.say({ said: "Adding “" + what.text.trim() + "”… One from Flathub can take a few minutes." })
        Bus.call("apps", "add", { what: what.text.trim() }, (r, wrong) => { busy = false; if (wrong !== undefined) return settings.say({ wrong: wrong }); settings.say({ said: "Added “" + r.name + "”. It’s in Apps on the bar." }); what.text = "" })
    }
    Component.onCompleted: load()
    Connections { target: Bus; function onEvent(service) { if (service === "apps") me.load() } }

    Part { text: "Add an App" }
    Row {
        spacing: Look.px(8)
        Field { id: what; width: Look.px(430); hint: "A file, a web address, or a Flathub name"; onEntered: me.add() }
        Press { label: "Add"; enabled: what.text !== "" && !me.busy; onPressed: me.add() }
    }
    Hint { text: "An .AppImage for Linux, an .exe or .msi for Windows, https://… for a web app, a name such as org.blender.Blender from Flathub, or container:debian for somewhere to build software. Dropping a file here works too. Each gets its own walls: nothing it does can reach your files until you say so." }
    DropArea { width: parent.width; height: Look.px(1); onDropped: e => { if (e.hasUrls) { what.text = decodeURIComponent(String(e.urls[0]).replace("file://", "")); me.add() } } }
    Part { text: "Installed" }
    Rows {
        Repeater {
            model: me.apps
            Row2 {
                required property var modelData
                width: parent.width; height: Look.px(50)
                title: modelData.name; under: me.kinds[modelData.kind] + (modelData.about ? "  ·  " + modelData.about : ""); icon: modelData.icon || "app"
                Words { visible: me.sure === modelData.id; text: "What it kept goes to the Bin."; dim: true; anchors.verticalCenter: parent.verticalCenter }
                Press { visible: me.sure === modelData.id; label: "Cancel"; onPressed: me.sure = "" }
                Press { visible: modelData.added; label: me.sure === modelData.id ? "Remove" : "Remove…"; onPressed: me.sure === modelData.id ? me.ask("apps", "remove", { id: modelData.id }, () => me.settings.say({ said: "Removed “" + modelData.name + "”." })) : me.sure = modelData.id }
            }
        }
    }
    Part { text: "Plug-ins" }
    Hint { text: me.plugins.length ? "Any of these opens by itself, with no DAW, each in its own process. Connect it to a keyboard or an app in Connections." : "Drag plug-ins into Plug-ins, in your Home: VST3, CLAP or LV2, made for Linux. Kalibre looks for them there. VST3 and LV2 ones also open by themselves from here." }
    Rows {
        Repeater {
            model: me.plugins
            Row2 { required property var modelData; width: parent.width; height: Look.px(40); title: modelData.name; side: (modelData.format || "").toUpperCase(); icon: "plug"; Press { label: "Open"; onPressed: me.ask("apps", "open", { id: modelData.id }) } }
        }
    }
}
