import QtQuick
import QtMultimedia
import Kalibre

// A file, live, in its own place in the list, as Kalibre's rack shows a
// plug-in: heard, watched, read, without opening an app.
Item {
    id: me
    property string path
    property var view: null
    property string wrong
    signal go(string how, string what)
    signal show(string path)
    signal say(var r)
    property bool correcting: false
    property var about: null
    implicitHeight: body.implicitHeight + Look.px(36)

    Component.onCompleted: {
        Bus.call("index", "preview", { path: path }, (r, w) => { if (w !== undefined) wrong = w; else view = r })
        look()
    }
    function look() { Bus.call("index", "about", { path: path }, r => { if (r) about = r }) }
    function correct(kind) {
        correcting = false
        if (kind) Bus.call("index", "correct", { path: path, kind: kind }, (r, w) => { me.say(w !== undefined ? { wrong: w } : { said: "It’s remembered as “" + kind + "”." }); look() })
    }

    function time(s) { s = Math.max(0, Math.floor(s)); return Math.floor(s / 60) + ":" + String(s % 60).padStart(2, "0") }

    Rectangle {
        anchors { fill: parent; leftMargin: Look.px(8); rightMargin: Look.px(8); topMargin: Look.px(2); bottomMargin: Look.px(6) }
        color: Look.ground
        border.color: Look.rule
        radius: Look.px(8)
    }
    Column {
        id: body
        anchors { left: parent.left; right: parent.right; top: parent.top; margins: Look.px(20); topMargin: Look.px(14) }
        spacing: Look.px(12)
        Words { visible: !me.view && !me.wrong; dim: true; text: "Opening…" }
        Words { visible: me.wrong; text: me.wrong; color: Look.warnText; width: parent.width; wrapMode: Text.Wrap }
        Loader {
            width: parent.width
            sourceComponent: me.view ? ({ sound: sound, film: film, picture: picture, pages: pages, text: words, midi: midi, song: song, none: none })[me.view.as] : null
        }

        // What KalibreOS makes of it, and what it's tied to.
        Column {
            visible: !!me.about
            width: parent.width
            spacing: Look.px(8)
            Row {
                width: parent.width; spacing: Look.px(12)
            Words {
                width: parent.width - fix.width - Look.px(12); wrapMode: Text.Wrap; anchors.verticalCenter: parent.verticalCenter
                text: me.about ? (me.about.kind || "File") + (me.about.why ? ". " + me.about.why : "") : ""
                dim: true
            }
                Press { id: fix; label: "Correct…"; onPressed: me.correcting = !me.correcting }
            }
            Row {
                visible: me.correcting; spacing: Look.px(8)
                Field { id: kind; width: Look.px(260); hint: "What is it? Drum Loop, Invoice"; onVisibleChanged: if (visible) input.forceActiveFocus(); onEntered: me.correct(text) }
                Press { label: "Remember"; enabled: kind.text !== ""; onPressed: me.correct(kind.text) }
                Press { label: "Cancel"; onPressed: me.correcting = false }
            }
            Flow {
                width: parent.width; spacing: Look.px(6)
                Repeater {
                    model: me.about ? me.about.ties.filter(t => t.others > 0 || t.how !== "date") : []
                    Press {
                        required property var modelData
                        icon: modelData.how
                        label: modelData.how === "project" ? modelData.what.split("/").pop() : modelData.how === "date" ? Qt.formatDate(new Date(modelData.what + "T12:00"), "d MMM yyyy") : modelData.what
                        about: "Show everything of " + label
                        onPressed: me.go(modelData.how, modelData.what)
                    }
                }
            }
            Repeater {
                model: me.about ? [["Uses", me.about.needs], ["Used by", me.about.used_by]].filter(g => g[1].length) : []
                Column {
                    required property var modelData
                    width: parent.width; spacing: Look.px(6)
                    Words { text: modelData[0]; bold: true }
                    Flow {
                        width: parent.width; spacing: Look.px(6)
                        Repeater {
                            model: modelData[1]
                            Press { required property var modelData; label: modelData.name; about: "Show " + modelData.name; onPressed: me.show(modelData.path) }
                        }
                    }
                }
            }
        }
    }

    // One player for sound and film: made only when asked to play.
    component Player: MediaPlayer {
        source: Files.url(me.path)
        audioOutput: AudioOutput {}
        onErrorOccurred: (e, text) => me.wrong = "It couldn’t be played: " + text
    }

    Component {
        id: sound
        Column {
            spacing: Look.px(8)
            Player { id: player }
            Rectangle {
                width: parent.width; height: Look.px(96); radius: Look.px(6); color: Look.roll
                clip: true
                Canvas {
                    id: wave
                    anchors { fill: parent; margins: Look.px(6) }
                    readonly property color ink: Look.audio
                    onInkChanged: requestPaint()
                    onWidthChanged: requestPaint()
                    onPaint: {
                        const c = getContext("2d"), p = me.view.peaks, mid = height / 2
                        c.reset(); c.fillStyle = ink
                        const loud = Math.max(0.05, ...p.map(v => Math.max(-v[0], v[1])))
                        for (let x = 0; x < width; ++x) {
                            const a = Math.floor(x / width * p.length), b = Math.max(a + 1, Math.floor((x + 1) / width * p.length))
                            let lo = 0, hi = 0
                            for (let i = a; i < b && i < p.length; ++i) { lo = Math.min(lo, p[i][0]); hi = Math.max(hi, p[i][1]) }
                            c.fillRect(x, mid - hi / loud * mid, 1, Math.max(1, (hi - lo) / loud * mid))
                        }
                    }
                }
                Rectangle {   // the playhead
                    visible: player.playbackState !== MediaPlayer.StoppedState
                    width: Look.px(2); height: parent.height; color: Look.focus
                    x: Look.px(6) + (player.duration ? player.position / player.duration : 0) * wave.width
                }
                TapHandler { onTapped: e => { player.play(); player.position = Math.max(0, (e.position.x - Look.px(6)) / wave.width) * me.view.seconds * 1000 } }
            }
            Row {
                spacing: Look.px(10)
                Press { icon: player.playing ? "stop" : "play"; label: player.playing ? "Stop" : "Play"; onPressed: player.playing ? player.stop() : player.play() }
                Press { label: "Loop"; toggles: true; on: player.loops === MediaPlayer.Infinite; onPressed: player.loops = on ? 1 : MediaPlayer.Infinite }
                Words {
                    dim: true; anchors.verticalCenter: parent.verticalCenter
                    readonly property var f: me.view.facts
                    text: [me.time(player.playing ? player.position / 1000 : me.view.seconds), f.rate ? f.rate / 1000 + " kHz" : "", f.bits ? f.bits + "-bit" : "", f.channels === 1 ? "Mono" : f.channels === 2 ? "Stereo" : f.channels ? f.channels + " channels" : ""].filter(t => t).join("  ·  ")
                }
            }
        }
    }
    Component {
        id: film
        Column {
            spacing: Look.px(8)
            Player { id: player; videoOutput: screen }
            Rectangle {
                readonly property var f: me.view.facts
                width: Math.min(parent.width, Look.px(720)); height: width * (f.height && f.width ? Math.min(1, f.height / f.width) : 9 / 16)
                color: Look.roll; radius: Look.px(6); clip: true
                Image { anchors.fill: parent; source: Files.url(me.view.poster); fillMode: Image.PreserveAspectFit; visible: player.playbackState === MediaPlayer.StoppedState }
                VideoOutput { id: screen; anchors.fill: parent; visible: player.playbackState !== MediaPlayer.StoppedState }
                TapHandler { onTapped: player.playing ? player.pause() : player.play() }
            }
            Row {
                spacing: Look.px(10)
                Press { icon: player.playing ? "pause" : "play"; label: player.playing ? "Pause" : "Play"; onPressed: player.playing ? player.pause() : player.play() }
                Level { width: Look.px(260); about: "Place in the film"; anchors.verticalCenter: parent.verticalCenter; value: player.duration ? player.position / player.duration : 0; onMoved: v => player.position = v * player.duration }
                Words { dim: true; anchors.verticalCenter: parent.verticalCenter; text: me.time(player.position / 1000) + " of " + me.time(me.view.facts.seconds || 0) + "  ·  " + me.view.facts.width + " × " + me.view.facts.height }
            }
        }
    }
    Component {
        id: picture
        Item {
            implicitHeight: Look.px(340)
            Image {
                anchors { top: parent.top; bottom: parent.bottom; left: parent.left }
                width: Math.min(parent.width, implicitWidth * height / Math.max(1, implicitHeight))
                source: Files.url(me.view.picture)
                fillMode: Image.PreserveAspectFit; horizontalAlignment: Image.AlignLeft
                mipmap: true; asynchronous: false
            }
        }
    }
    Component {
        id: pages
        ListView {
            implicitHeight: Look.px(430)
            orientation: ListView.Horizontal
            spacing: Look.px(12); clip: true
            model: me.view.pages
            delegate: Image { required property string modelData; height: Look.px(430); width: height * implicitWidth / Math.max(1, implicitHeight); source: Files.url(modelData); mipmap: true }
        }
    }
    Component {
        id: words
        Rectangle {
            implicitHeight: Math.min(Look.px(320), t.implicitHeight + Look.px(20)); color: Look.sunken; radius: Look.px(6); clip: true
            Flickable {
                id: f
                anchors { fill: parent; margins: Look.px(10) }
                contentHeight: t.implicitHeight; contentWidth: width
                TextEdit { id: t; width: parent.width; readOnly: true; selectByMouse: true; wrapMode: Text.Wrap; textFormat: TextEdit.PlainText; text: me.view.text; color: Look.text; selectionColor: Look.control; selectedTextColor: Look.ink; font.pixelSize: Look.px(13) }
            }
            Scroll { of: f }
        }
    }
    Component {
        id: midi
        Rectangle {
            implicitHeight: Look.px(130); color: Look.roll; radius: Look.px(6)
            Canvas {
                anchors { fill: parent; margins: Look.px(8) }
                readonly property color ink: Look.midi
                readonly property color bars: Look.rule
                onInkChanged: requestPaint()
                onWidthChanged: requestPaint()
                onPaint: {
                    const c = getContext("2d"), n = me.view.notes, beats = Math.max(1, Math.ceil(me.view.beats / 4) * 4)
                    c.reset(); c.fillStyle = bars
                    for (let b = 0; b <= beats; b += 4) c.fillRect(Math.round(b / beats * (width - 1)), 0, 1, height)
                    const lo = Math.min(...n.map(x => x[2])) - 1, hi = Math.max(...n.map(x => x[2])) + 2, h = Math.max(2, height / (hi - lo))
                    for (const x of n) { c.globalAlpha = 0.5 + x[3] / 254; c.fillStyle = ink; c.fillRect(x[0] / beats * width, height - (x[2] - lo + 1) * h, Math.max(2, x[1] / beats * width - 1), h - 1) }
                }
            }
        }
    }
    Component {
        id: song
        Column {
            spacing: Look.px(3)
            Repeater {
                model: me.view.tracks.slice(0, 16)
                Rectangle {
                    required property var modelData
                    required property int index
                    width: parent.width; height: Look.px(26); color: Look.sunken; radius: Look.px(3)
                    Rectangle { width: Look.px(4); height: parent.height; color: modelData.kind === "midi" ? Look.midi : modelData.kind === "folder" ? Look.control : Look.audio }
                    Words { text: modelData.name || "Track " + (index + 1); x: Look.px(14); anchors.verticalCenter: parent.verticalCenter }
                }
            }
            Words { visible: me.view.tracks.length > 16; dim: true; text: "and " + (me.view.tracks.length - 16) + " more tracks" }
        }
    }
    Component { id: none; Words { text: me.view.why; dim: true; wrapMode: Text.Wrap } }
}
