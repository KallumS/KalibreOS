import QtQuick
import QtQuick.Window
import Kalibre
import "parts"

// The desk: the menu bar on the left edge, what opens from it, questions and
// messages at the top. What's happening is near the top of the bar and the
// apps below it: nothing important at the bottom (Kalibre's 0095).
Window {
    id: bar
    readonly property real wide: Look.px(76)
    width: wide
    height: 900
    visible: false   // until it’s pinned: before that the desk makes it the whole screen, and moves every window out of its way
    color: Look.bar
    title: "Menu Bar"

    property string open: ""            // the panel showing: "", system, sound, ai, apps
    property var sound: ({ nodes: [] })
    property var ai: ({})
    property var apps: []
    property var about: ({})
    property var questions: []
    property var progress: null
    property string clock

    readonly property var output: (sound.nodes || []).find(n => n.kind === "output" && n.default)
    readonly property var pinned: apps.filter(a => a.in_bar || a.running)

    function toggle(panel) { open = open === panel ? "" : panel }
    function ask(service, method, params, then) {
        Bus.call(service, method, params, (r, wrong) => { if (wrong !== undefined) message.say({ wrong: wrong }); else if (then) then(r) })
    }
    function openApp(app) {
        open = ""
        if (app.running) Desk.raise(app.id)
        else ask("apps", "open", { id: app.id })
    }
    function refresh(service) {
        if (service === "audio") Bus.call("audio", "state", {}, r => { if (r) sound = r })
        if (service === "mcp") Bus.call("mcp", "state", {}, r => { if (r) ai = r })
        if (service === "apps") Bus.call("apps", "list", {}, r => { if (r) apps = r })
        if (service === "permit") Bus.call("permit", "pending", {}, r => { if (r) questions = r })
        if (service === "system") Bus.call("system", "about", {}, r => {
            if (r) about = r
            if (r && r.undone) message.say({ said: (r.undone.build ? "Build " + r.undone.build : "The update") + " didn’t start properly, so KalibreOS went back to the one before. Your files weren’t touched.", about: "undone" })
        })
    }

    Component.onCompleted: {
        Desk.place(bar, "bar")
        if (!Desk.rendering) bar.visible = true
        for (const s of ["audio", "mcp", "apps", "permit", "system"]) { Bus.listen(s); refresh(s) }
        if (Desk.show && Desk.show.open) open = Desk.show.open
        Desk.ready()
    }
    onWideChanged: Desk.widen(bar, wide)
    Connections {
        target: Bus
        function onEvent(service, what, params) {
            if (what === "progress") { bar.progress = params.part < 1 ? params : null; return }
            if (service === "audio" && what === "changed") bar.sound = params
            else bar.refresh(service)
            if (service === "apps" && params && params.crashed)
                message.say({ wrong: params.name + " closed unexpectedly. Nothing else was affected. Open it again from the bar.", about: params.app })
            if (service === "apps" && (what === "opened" || what === "ready")) message.settled(params.app)
            if (service === "apps" && what === "opened" && params.first)
                message.say({ said: "Getting Windows ready for " + params.name + ". This takes up to a minute, the first time only.", about: params.app })
        }
    }
    Timer {
        interval: 1000; running: true; repeat: true; triggeredOnStart: true
        onTriggered: bar.clock = Desk.rendering ? "10:24" : new Date().toLocaleTimeString(Qt.locale(), "HH:mm")
    }

    component Item1: Item {
        id: it
        property string label
        property string icon
        property string picture
        property bool on: false          // its panel is open, or it's a thing that's on
        property bool running: false
        property color mark: "transparent"
        signal pressed()
        width: bar.wide
        height: Look.px(58)
        readonly property real radius: Look.px(8)
        activeFocusOnTab: true
        Accessible.role: Accessible.Button
        Accessible.name: label
        Accessible.onPressAction: pressed()
        Keys.onSpacePressed: pressed()
        Keys.onReturnPressed: pressed()
        Rectangle {
            id: plate
            anchors { fill: parent; leftMargin: Look.px(6); rightMargin: Look.px(6); topMargin: Look.px(2); bottomMargin: Look.px(2) }
            radius: it.radius
            color: it.on ? Look.accent : tap.pressed ? Look.frameHover : over.hovered ? Look.rule : "transparent"
            Behavior on color { enabled: Look.fades; ColorAnimation { duration: 140 } }
            Rectangle { anchors.fill: parent; radius: parent.radius; color: "transparent"; border.color: Look.focus; border.width: Look.px(2); visible: it.activeFocus }
        }
        Column {
            anchors.centerIn: parent
            spacing: Look.px(4)
            Icon { visible: !it.picture; name: it.icon; size: Look.px(22); color: it.on ? Look.ink : Look.text; anchors.horizontalCenter: parent.horizontalCenter }
            Image { visible: it.picture; source: it.picture; width: Look.px(24); height: width; sourceSize: Qt.size(96, 96); anchors.horizontalCenter: parent.horizontalCenter }
            Words { text: it.label; points: 11; width: bar.wide - Look.px(14); horizontalAlignment: Text.AlignHCenter; color: it.on ? Look.ink : Look.text }
        }
        // Running: a mark at the edge, and words for who can't see it.
        Rectangle { visible: it.running; x: 0; width: Look.px(3); height: Look.px(20); radius: width / 2; color: Look.accent; anchors.verticalCenter: parent.verticalCenter }
        Rectangle { visible: it.mark.a > 0; width: Look.px(8); height: width; radius: width / 2; color: it.mark; x: parent.width - Look.px(20); y: Look.px(8) }
        Accessible.description: running ? "Running" : ""
        HoverHandler { id: over }
        Tap { id: tap; onTapped: it.pressed() }
    }

    Column {
        id: status
        width: bar.wide
        topPadding: Look.px(6)
        Item1 { label: "KalibreOS"; icon: "kalibre"; on: bar.open === "system"; onPressed: bar.toggle("system") }
        Words { text: bar.clock; width: parent.width; horizontalAlignment: Text.AlignHCenter; bold: true; points: 15; bottomPadding: Look.px(6); topPadding: Look.px(2) }
        Item1 {
            label: (bar.sound.buffer_ms !== undefined ? bar.sound.buffer_ms.toFixed(1) + " ms" : "Sound")
            icon: bar.output && bar.output.mute ? "muted" : "sound"
            on: bar.open === "sound"
            onPressed: bar.toggle("sound")
        }
        Item1 {
            label: bar.ai.doing ? "Working" : "AI"
            icon: "ai"
            on: bar.open === "ai"
            // An AI that can act is always shown as such.
            mark: bar.ai.on ? Look.accent : "transparent"
            onPressed: bar.toggle("ai")
        }
        Rectangle { width: parent.width - Look.px(20); height: 1; color: Look.rule; anchors.horizontalCenter: parent.horizontalCenter }
        Item { width: 1; height: Look.px(6) }
        Item1 { label: "Apps"; icon: "apps"; on: bar.open === "apps"; onPressed: bar.toggle("apps") }
        Item1 { label: "Explorer"; icon: "folder"; onPressed: { bar.open = ""; Desk.explorer() } }
        Item1 { label: "Settings"; icon: "settings"; onPressed: { bar.open = ""; Desk.settings() } }
    }
    ListView {
        id: list
        anchors { top: status.bottom; bottom: parent.bottom; left: parent.left }
        width: bar.wide
        clip: true
        model: bar.pinned
        delegate: Item1 {
            required property var modelData
            label: modelData.name
            icon: modelData.icon || (modelData.kind === "web" ? "globe" : modelData.kind === "plugin" ? "plug" : "app")
            picture: modelData.picture || ""
            running: modelData.running
            onPressed: bar.openApp(modelData)
        }
    }
    Rectangle { x: bar.wide - 1; height: parent.height; width: 1; color: Look.rule }

    // The ground behind every window: plain, so it's never brighter than the work.
    Window {
        id: ground
        visible: false
        color: Look.roll
        title: "Desk"
        width: 1600; height: 900
        Component.onCompleted: { Desk.place(ground, "ground"); if (!Desk.rendering) visible = true }
        Tap { onTapped: bar.open = "" }
    }

    Window {
        id: panel
        width: Look.px(372)
        height: 900
        color: "transparent"
        title: "Panel"
        visible: bar.open !== "" && !Desk.rendering
        Component.onCompleted: Desk.place(panel, "panel")
        onActiveChanged: if (!active && !bar.active) bar.open = ""
        PanelBody { desk: bar; width: parent.width; height: parent.height }
    }

    // Questions, one at a time, at the top.
    Window {
        id: asking
        width: Look.px(520)
        height: question.implicitHeight
        color: "transparent"
        title: "Question"
        visible: bar.questions.length > 0 && !Desk.rendering
        Component.onCompleted: Desk.place(asking, "top", Look.px(16))
        Question {
            id: question
            width: parent.width
            about: bar.questions[0] || null
            waiting: bar.questions.length - 1
            onAnswered: (id, answer) => bar.ask("permit", "answer", { id: id, answer: answer })
        }
    }
    Window {
        id: messages
        width: Look.px(640)
        height: Math.max(1, message.height)
        color: "transparent"
        title: "Message"
        visible: message.said !== "" && !Desk.rendering && !asking.visible
        Component.onCompleted: Desk.place(messages, "top", Look.px(16))
        Rectangle {
            anchors.fill: parent
            radius: Look.px(10); color: Look.raised; border.color: Look.rule; clip: true
            Message { id: message; width: parent.width; color: "transparent"; onDismissed: about => { if (about === "undone") Bus.call("system", "read", {}, () => {}) } }
        }
    }
    // In a picture (kos-ui render), the desk is one window: the same parts, laid where they go.
    Loader {
        anchors { fill: parent; leftMargin: bar.wide }
        active: Desk.rendering
        sourceComponent: Rectangle {
            color: Look.roll
            PanelBody { desk: bar; width: Look.px(372); height: parent.height; visible: bar.open !== "" }
            Question { visible: !!about; width: Look.px(520); y: Look.px(16); anchors.horizontalCenter: parent.horizontalCenter; about: Desk.show && Desk.show.question || null; waiting: 0 }
        }
    }
}
