import QtQuick
import QtQuick.Window
import Kalibre
import "parts"

// The Explorer: the same files three ways. Folders, as the person made them;
// Kinds, by what they are; Connections, by what they go with.
Window {
    id: win
    width: 1280; height: 860
    minimumWidth: Look.px(640); minimumHeight: Look.px(420)
    visible: true
    color: Look.ground
    title: heading + " — Explorer"

    property string way: "folders"          // folders, kinds, connections
    property string at: Files.home          // the folder, kind, or thing connected to
    property string how: "project"          // connections by: project, person, app, date
    property string heading: way === "connections" && how === "date" && at ? day(at) : way === "folders" ? (at === Files.home ? "Home" : at.split("/").pop()) : way === "search" ? "Search" : how === "project" && way === "connections" ? at.split("/").pop() : at
    property var rows: []
    property var chosen: []                 // paths
    property var opened: ({})               // paths shown in place
    property var known: ({})                // what the index says, by path
    property var side: []
    property var past: []
    property string renaming: ""

    readonly property var signs: ({ sound: "wave", midi: "note", film: "film", picture: "picture", paper: "paper", text: "text", project: "song" })
    readonly property var endings: ({ wav: "sound", aif: "sound", aiff: "sound", flac: "sound", mp3: "sound", ogg: "sound", m4a: "sound", mid: "midi", mp4: "film", mov: "film", mkv: "film", png: "picture", jpg: "picture", jpeg: "picture", webp: "picture", pdf: "paper", txt: "text", md: "text", kalibre: "project", rpp: "project", als: "project" })

    function size(n) { return n < 1000 ? n + " bytes" : n < 1e6 ? Math.round(n / 1000) + " KB" : n < 1e9 ? (n / 1e6).toFixed(1) + " MB" : (n / 1e9).toFixed(1) + " GB" }
    function when(secs) { return Qt.formatDate(new Date(secs * 1000), "d MMM yyyy") }
    function day(d) { return Qt.formatDate(new Date(d + "T12:00"), "d MMMM yyyy") || d }
    function facts(k) {
        const f = k.facts || {}
        return [k.kind, f.bpm ? Math.round(f.bpm) + " BPM" : "", f.bars ? f.bars + (f.bars === 1 ? " bar" : " bars") : "", f.key, f.note, f.amount, f.seconds && !f.bars ? f.seconds < 10 ? f.seconds.toFixed(1) + " s" : Math.floor(f.seconds / 60) + ":" + String(Math.floor(f.seconds % 60)).padStart(2, "0") : ""].filter(t => t).join("  ·  ")
    }
    function go(newWay, newAt, newHow) {
        past = past.concat([{ way: way, at: at, how: how }])
        way = newWay; at = newAt; if (newHow) how = newHow
        chosen = []; opened = ({}); find.text = ""
        load()
    }
    function back() {
        if (!past.length) return
        const p = past[past.length - 1]
        past = past.slice(0, -1); way = p.way; at = p.at; how = p.how; chosen = []; opened = ({}); load()
    }
    function load() {
        const mine = way + at + how
        const fromIndex = r => { if (r && mine === way + at + how) { const k = {}; r.forEach(f => k[f.path] = f); known = k; rows = r } }
        if (way === "folders") {
            rows = Files.list(at)
            Bus.call("index", "in_folder", { folder: at }, r => { if (r && mine === way + at + how) { const k = {}; r.forEach(f => k[f.path] = f); known = k } })
        } else if (way === "kinds") Bus.call("index", "of_kind", { kind: at }, fromIndex)
        else if (way === "connections") Bus.call("index", "connected", { how: how, what: at }, fromIndex)
        else Bus.call("index", "search", { words: at }, fromIndex)
        loadSide()
    }
    function loadSide() {
        if (way === "folders" || way === "search") side = Files.places()
        else if (way === "kinds") Bus.call("index", "kinds", {}, r => { if (r) { side = r; if (!at) go("kinds", r.length ? r[0].what : "") } })
        else Bus.call("index", "groups", { how: how }, r => { if (r) { side = r; if (!at && r.length) { at = r[0].what; load() } else if (!r.length) rows = [] } })
    }
    function flip(path) { const o = Object.assign({}, opened); if (o[path]) delete o[path]; else o[path] = true; opened = o }
    function show(path) { go("folders", Files.parent(path)); chosen = [path]; const o = {}; o[path] = true; opened = o; Qt.callLater(() => list.positionViewAtIndex(rows.findIndex(r => r.path === path), ListView.Contain)) }
    function open(row) {
        if (row.folder) return go("folders", row.path)
        Bus.call("apps", "open_file", { path: row.path }, (r, wrong) => message.say({ said: wrong !== undefined ? "" : "Opened “" + row.name + "”.", wrong: wrong }))
    }
    function choose(path, more) { chosen = more ? (chosen.indexOf(path) >= 0 ? chosen.filter(p => p !== path) : chosen.concat([path])) : [path] }
    function did(r) { message.say(r); chosen = []; load() }

    Component.onCompleted: {
        Bus.listen("index")
        const s = Desk.show
        if (s && s.way) { way = s.way; how = s.how || how; at = s.at || "" ; if (s.search) { way = "search"; at = s.search; find.text = s.search } }
        else if (s && s.at && Files.isFolder(s.at)) at = s.at
        load()
        if (s && s.open) { const o = {}; s.open.forEach(p => o[p] = true); opened = o; chosen = s.open.slice(0, 1) }
        list.forceActiveFocus()
    }
    Connections { target: Bus; function onEvent(service) { if (service === "index") again.restart() } }
    Connections { target: Desk; function onAsked(what) { if (what) win.go("folders", what); win.requestActivate() } }
    Connections { target: Files; function onChanged() { again.restart() } }
    Timer { id: again; interval: 250; onTriggered: if (!win.renaming) win.load() }

    Shortcut { sequences: [StandardKey.Undo]; onActivated: win.did(Files.undo()) }
    Shortcut { sequences: ["Alt+Left", "Backspace"]; enabled: !find.input.activeFocus && !win.renaming; onActivated: win.back() }
    Shortcut { sequence: "Ctrl+F"; onActivated: find.input.forceActiveFocus() }
    Shortcut { sequence: "Delete"; enabled: win.chosen.length > 0 && !win.renaming && !find.input.activeFocus; onActivated: win.did(Files.bin(win.chosen)) }
    Shortcut { sequence: "Space"; enabled: win.chosen.length === 1 && !win.renaming && !find.input.activeFocus; onActivated: win.flip(win.chosen[0]) }
    Shortcut { sequence: "F2"; enabled: win.chosen.length === 1; onActivated: win.renaming = win.chosen[0] }
    Shortcut { sequence: StandardKey.SelectAll; enabled: !find.input.activeFocus && !win.renaming; onActivated: win.chosen = win.rows.map(r => r.path) }

    // The top: where you are, and finding.
    Rectangle {
        id: top
        width: parent.width; height: Look.px(52); color: Look.ground
        Row {
            anchors { left: parent.left; leftMargin: Look.px(14); verticalCenter: parent.verticalCenter }
            spacing: Look.px(8)
            Press { icon: "left"; about: "Back"; enabled: win.past.length > 0; onPressed: win.back() }
            Press { icon: "up"; about: "Folder Above"; visible: win.way === "folders"; enabled: win.at !== Files.home && win.at !== "/"; onPressed: win.go("folders", Files.parent(win.at)) }
            Repeater {
                model: win.way === "folders" ? Files.steps(win.at) : []
                Row {
                    required property var modelData
                    required property int index
                    readonly property bool here: modelData.path === win.at
                    spacing: Look.px(6)
                    anchors.verticalCenter: parent ? parent.verticalCenter : undefined
                    Icon { visible: index > 0; name: "right"; size: Look.px(12); color: Look.textDim; anchors.verticalCenter: parent.verticalCenter }
                    Words { text: modelData.name; bold: here; points: 15; dim: !here; anchors.verticalCenter: parent.verticalCenter; Accessible.role: Accessible.Link; TapHandler { onTapped: if (!here) win.go("folders", modelData.path) } }
                }
            }
            Words { visible: win.way !== "folders"; text: win.heading; bold: true; points: 15; anchors.verticalCenter: parent.verticalCenter }
        }
        Row {
            anchors { right: parent.right; rightMargin: Look.px(14); verticalCenter: parent.verticalCenter }
            spacing: Look.px(8)
            Press { visible: win.chosen.length === 1; label: "Open"; onPressed: win.open(win.rows.find(r => r.path === win.chosen[0])) }
            Press { visible: win.chosen.length === 1; label: "Rename…"; onPressed: win.renaming = win.chosen[0] }
            Press { visible: win.chosen.length > 0; label: "Move to Bin"; onPressed: win.did(Files.bin(win.chosen)) }
            Press { visible: win.way === "folders" && win.chosen.length === 0; label: "New Folder"; onPressed: { const r = Files.makeFolder(win.at); win.did(r); if (r.path) win.renaming = r.path } }
            Field {
                id: find; width: Look.px(250); hint: "Search: drum loop 96"
                onEdited: { if (text.length > 1) { if (win.way !== "search") win.past = win.past.concat([{ way: win.way, at: win.at, how: win.how }]); win.way = "search"; win.at = text; win.load() } }
            }
        }
        Rectangle { anchors { left: parent.left; right: parent.right; bottom: parent.bottom } height: 1; color: Look.rule }
    }
    Message { id: message; anchors { top: top.bottom; left: parent.left; right: parent.right } canUndo: Files.canUndo; onUndo: win.did(Files.undo()) }

    // The side: ways in.
    Item {
        id: left
        anchors { top: message.bottom; bottom: parent.bottom; left: parent.left }
        width: Look.px(318)
        Column {
            id: ways
            x: Look.px(14); y: Look.px(12); width: parent.width - Look.px(28); spacing: Look.px(8)
            Tabs {
                width: parent.width
                value: win.way
                choices: [{ label: "Folders", value: "folders" }, { label: "Kinds", value: "kinds" }, { label: "Connections", value: "connections" }]
                onChosen: v => win.go(v, v === "folders" ? Files.home : "")
            }
            Tabs {
                visible: win.way === "connections"
                width: parent.width
                value: win.how
                choices: [{ label: "Projects", value: "project" }, { label: "People", value: "person" }, { label: "Apps", value: "app" }, { label: "Dates", value: "date" }]
                onChosen: v => win.go("connections", "", v)
            }
        }
        Rectangle {
            anchors { top: ways.bottom; topMargin: Look.px(12); bottom: parent.bottom; bottomMargin: Look.px(14); left: parent.left; right: parent.right; leftMargin: Look.px(14); rightMargin: Look.px(6) }
            color: Look.sunken; radius: Look.px(6)
            ListView {
                id: sides
                anchors { fill: parent; margins: Look.px(4) }
                clip: true
                model: win.side
                delegate: Row2 {
                    required property var modelData
                    readonly property string its: modelData.path || modelData.what || ""
                    width: sides.width
                    title: modelData.name || (win.way === "connections" && win.how === "project" ? its.split("/").pop() : win.way === "connections" && win.how === "date" ? win.day(its) : its)
                    side: modelData.count !== undefined ? String(modelData.count) : ""
                    icon: modelData.path ? (modelData.drive ? "drive" : "folder") : win.way === "connections" ? win.how : ""
                    on: its === win.at
                    onPressed: win.go(win.way === "search" ? "folders" : win.way, its)
                    onTwice: win.go(win.way === "search" ? "folders" : win.way, its)
                    DropArea { anchors.fill: parent; enabled: !!modelData.path; onDropped: win.did(Files.move(win.chosen, its)) }
                }
            }
            Scroll { of: sides }
        }
    }

    // The files.
    Rectangle {
        id: main
        anchors { top: message.bottom; topMargin: Look.px(12); bottom: parent.bottom; bottomMargin: Look.px(14); left: left.right; leftMargin: Look.px(6); right: parent.right; rightMargin: Look.px(14) }
        color: Look.sunken; radius: Look.px(6)
        ListView {
            id: list
            anchors { fill: parent; margins: Look.px(4); rightMargin: Look.px(12) }
            clip: true
            model: win.rows
            activeFocusOnTab: true
            boundsBehavior: Flickable.StopAtBounds
            cacheBuffer: 400
            Keys.onDownPressed: step(1)
            Keys.onUpPressed: step(-1)
            Keys.onReturnPressed: { const r = win.rows.find(r => r.path === win.chosen[0]); if (r) win.open(r) }
            function step(by) {
                const i = Math.max(0, Math.min(win.rows.length - 1, win.rows.findIndex(r => r.path === win.chosen[0]) + by))
                if (win.rows[i]) { win.chosen = [win.rows[i].path]; positionViewAtIndex(i, ListView.Contain) }
            }
            delegate: Column {
                id: entry
                required property var modelData
                readonly property var k: win.known[modelData.path] || {}
                readonly property bool shown: !!win.opened[modelData.path]
                width: list.width
                Rectangle {
                    width: parent.width; height: Look.px(46); radius: Look.px(5)
                    readonly property bool on: win.chosen.indexOf(entry.modelData.path) >= 0
                    color: on ? Look.rule : drop.containsDrag ? Look.rule : over.hovered ? Look.raised : "transparent"
                    Accessible.role: Accessible.ListItem
                    Accessible.name: entry.modelData.name
                    Accessible.description: win.facts(entry.k)
                    Accessible.selected: on
                    // The triangle opens it in place.
                    Item {
                        id: tri
                        visible: !entry.modelData.folder
                        width: Look.px(30); height: parent.height
                        Icon { name: entry.shown ? "down" : "right"; size: Look.px(13); color: Look.textDim; anchors.centerIn: parent }
                        Accessible.role: Accessible.Button
                        Accessible.name: (entry.shown ? "Close " : "View ") + entry.modelData.name
                        TapHandler { onTapped: { win.choose(entry.modelData.path, false); win.flip(entry.modelData.path) } }
                    }
                    Icon { id: sign; x: Look.px(32); anchors.verticalCenter: parent.verticalCenter; size: Look.px(20)
                        color: entry.modelData.folder ? Look.control : Look.textDim
                        name: entry.modelData.folder ? "folder" : win.signs[entry.k.family || win.endings[entry.modelData.name.split(".").pop().toLowerCase()]] || "file" }
                    Column {
                        visible: win.renaming !== entry.modelData.path
                        anchors { left: sign.right; leftMargin: Look.px(12); right: sideWords.left; rightMargin: Look.px(12); verticalCenter: parent.verticalCenter }
                        Words { text: entry.modelData.name; width: parent.width }
                        Words { visible: text; text: entry.modelData.folder ? "" : win.facts(entry.k); dim: true; points: 11.5; width: parent.width }
                    }
                    Field {
                        visible: win.renaming === entry.modelData.path
                        anchors { left: sign.right; leftMargin: Look.px(8); verticalCenter: parent.verticalCenter }
                        width: Look.px(320); hint: "Name"
                        onVisibleChanged: if (visible) { text = entry.modelData.name; input.forceActiveFocus(); const dot = text.lastIndexOf("."); input.select(0, entry.modelData.folder || dot < 1 ? text.length : dot) }
                        onEntered: { win.renaming = ""; win.did(Files.rename(entry.modelData.path, text)) }
                        Keys.onEscapePressed: { win.renaming = ""; list.forceActiveFocus() }
                    }
                    Column {
                        id: sideWords
                        anchors { right: parent.right; rightMargin: Look.px(12); verticalCenter: parent.verticalCenter }
                        Words { text: entry.modelData.folder ? "" : win.size(entry.modelData.size); dim: true; points: 11.5; anchors.right: parent.right }
                        Words { text: win.when(entry.modelData.changed); dim: true; points: 11.5; anchors.right: parent.right }
                    }
                    HoverHandler { id: over }
                    TapHandler {
                        gesturePolicy: TapHandler.DragThreshold
                        onTapped: (e) => { list.forceActiveFocus(); win.choose(entry.modelData.path, e.modifiers & Qt.ControlModifier) }
                        onDoubleTapped: win.open(entry.modelData)
                    }
                    DragHandler { id: drag; target: ghost; onActiveChanged: { if (active) { if (!parent.on) win.choose(entry.modelData.path, false); ghost.words = win.chosen.length > 1 ? win.chosen.length + " items" : entry.modelData.name; ghost.Drag.start() } else ghost.Drag.drop() } }
                    DropArea { id: drop; anchors.fill: parent; enabled: !!entry.modelData.folder; onDropped: win.did(Files.move(win.chosen, entry.modelData.path)) }
                }
                Loader {
                    width: parent.width
                    active: entry.shown
                    height: active && item ? item.implicitHeight : 0
                    sourceComponent: Preview { width: list.width; path: entry.modelData.path; onGo: (how, what) => win.go("connections", what, how); onShow: p => win.show(p); onSay: r => message.say(r) }
                }
            }
        }
        Scroll { of: list }
        Column {
            visible: win.rows.length === 0
            anchors.centerIn: parent; spacing: Look.px(6)
            Words { text: win.way === "search" ? "Nothing found" : win.way === "folders" ? "This folder is empty" : "Nothing here yet"; bold: true; anchors.horizontalCenter: parent.horizontalCenter }
            Words { dim: true; anchors.horizontalCenter: parent.horizontalCenter; text: win.way === "search" ? "Try fewer words, or a kind, a tempo or a name." : win.way === "folders" ? "Drag files here, or save something in it." : "KalibreOS fills this in as it gets to know your files." }
        }
    }
    Rectangle {
        id: ghost
        property string words
        visible: Drag.active
        width: gw.implicitWidth + Look.px(20); height: Look.px(28); radius: Look.px(6); color: Look.raised; border.color: Look.edge; z: 10
        Drag.hotSpot.x: 8; Drag.hotSpot.y: 8
        Words { id: gw; text: ghost.words; anchors.centerIn: parent }
    }
}
