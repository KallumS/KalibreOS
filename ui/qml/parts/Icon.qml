import QtQuick
import QtQuick.Shapes
import Kalibre

// KalibreOS's own signs: lines on a 24-point square, in one colour.
Item {
    id: me
    property string name
    property color color: Look.text
    property real size: Look.px(20)
    implicitWidth: size
    implicitHeight: size
    readonly property var paths: ({
        "kalibre": "M5 3v18 M5 12h5 M19 3l-9 9 9 9",
        "folder": "M3 6.5a1.5 1.5 0 0 1 1.5-1.5h5l2 2.5h8a1.5 1.5 0 0 1 1.5 1.5v9a1.5 1.5 0 0 1-1.5 1.5h-15a1.5 1.5 0 0 1-1.5-1.5z",
        "settings": "M4 7h9 M17 7h3 M15 4.8v4.4 M4 17h3 M11 17h9 M9 14.8v4.4",
        "apps": "M4 4h6v6h-6z M14 4h6v6h-6z M4 14h6v6h-6z M14 14h6v6h-6z",
        "sound": "M4 9.5v5h3.5l5 4v-13l-5 4z M16 9a4.5 4.5 0 0 1 0 6 M18.5 6.5a8 8 0 0 1 0 11",
        "muted": "M4 9.5v5h3.5l5 4v-13l-5 4z M16 9.5l5 5 M21 9.5l-5 5",
        "ai": "M12 3l2.2 6.8 6.8 2.2-6.8 2.2-2.2 6.8-2.2-6.8-6.8-2.2 6.8-2.2z",
        "power": "M12 3v8 M7 6.2a8 8 0 1 0 10 0",
        "right": "M9 5l7 7-7 7", "left": "M15 5l-7 7 7 7", "down": "M5 9l7 7 7-7", "up": "M5 15l7-7 7 7",
        "play": "M7 4.5v15l12-7.5z", "stop": "M6 6h12v12h-12z", "pause": "M8 5v14 M16 5v14",
        "search": "M10.5 4a6.5 6.5 0 1 0 0 13a6.5 6.5 0 1 0 0-13 M15.5 15.5l5 5",
        "close": "M6 6l12 12 M18 6l-12 12",
        "wave": "M3 12h2 M7 8v8 M10.5 4v16 M14 8v8 M17.5 10v4 M21 12h.01",
        "note": "M9 18V6l11-2v11 M9 18a2.7 2.2 0 1 1-5.4 0a2.7 2.2 0 1 1 5.4 0 M20 15a2.7 2.2 0 1 1-5.4 0a2.7 2.2 0 1 1 5.4 0",
        "film": "M3 5h18v14h-18z M8 5v14 M16 5v14 M3 12h18",
        "picture": "M3 5h18v14h-18z M3 16l5-5 4 4 3-3 6 5 M15.5 9h.01",
        "paper": "M6 3h8l4 4v14h-12z M14 3v4h4 M9 12h6 M9 16h6",
        "text": "M5 6h14 M5 10h14 M5 14h14 M5 18h8",
        "song": "M4 5h16 M4 10h10 M8 15h12 M4 20h7",
        "file": "M6 3h8l4 4v14h-12z M14 3v4h4",
        "app": "M4 4h16v16h-16z M4 9h16",
        "drive": "M4 14h16v5h-16z M4 14l3-9h10l3 9 M16.5 16.5h.01",
        "person": "M12 4a4 4 0 1 0 0 8a4 4 0 1 0 0-8 M4.5 20.5a7.5 6 0 0 1 15 0",
        "date": "M4 5.5h16v15h-16z M4 10h16 M8 3v4 M16 3v4",
        "project": "M4 4h7v7h-7z M13 13h7v7h-7z M7.5 11v5.5h5.5",
        "undo": "M8 5l-4 4 4 4 M4 9h10a5.5 5.5 0 0 1 0 11h-4",
        "plug": "M9 3v5 M15 3v5 M6 8h12v3a6 6 0 0 1-12 0z M12 17v4",
        "mic": "M12 3.5a2.8 2.8 0 0 0-2.8 2.8v5a2.8 2.8 0 0 0 5.6 0v-5a2.8 2.8 0 0 0-2.8-2.8z M5.5 11a6.5 6.5 0 0 0 13 0 M12 17.5v3.5",
        "globe": "M12 3a9 9 0 1 0 0 18a9 9 0 1 0 0-18 M3 12h18 M12 3c-5 5-5 13 0 18 M12 3c5 5 5 13 0 18",
        "bluetooth": "M7 7.5l10 9-5 4.5v-18l5 4.5-10 9",
        "lock": "M5 11h14v9h-14z M8 11v-3.5a4 4 0 0 1 8 0v3.5",
        "look": "M12 3a9 9 0 1 0 0 18a9 9 0 1 0 0-18 M12 3v18 M12 8h7.8 M12 12.5h9 M12 17h7.3",
        "keyboard": "M3 6h18v12h-18z M6.5 10h1 M11.5 10h1 M16.5 10h1 M7.5 14h9",
        "update": "M12 4v11 M7 10.5l5 5 5-5 M5 20h14",
        "list": "M8.5 6h12 M8.5 12h12 M8.5 18h12 M4 6h.5 M4 12h.5 M4 18h.5",
        "tick": "M5 12.5l5 5 9.5-11",
        "warn": "M12 4l9.5 16h-19z M12 10v4.5 M12 17.5h.01"
    })
    readonly property bool solid: ["play", "stop"].indexOf(name) >= 0
    Shape {
        width: 24; height: 24
        scale: me.size / 24
        transformOrigin: Item.TopLeft
        preferredRendererType: Shape.CurveRenderer
        ShapePath {
            strokeColor: me.color
            strokeWidth: 1.8
            fillColor: me.solid ? me.color : "transparent"
            capStyle: ShapePath.RoundCap
            joinStyle: ShapePath.RoundJoin
            PathSvg { path: me.paths[me.name] || me.paths["file"] }
        }
    }
}
