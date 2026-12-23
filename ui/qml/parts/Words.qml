import QtQuick
import Kalibre

// Text. Every word on screen is one of these, so it scales and themes itself.
Text {
    property bool dim: false
    property bool bold: false
    property real points: 13
    color: dim ? Look.textDim : Look.text
    font.pixelSize: Look.px(points)
    font.weight: bold ? Font.DemiBold : Font.Normal
    textFormat: Text.PlainText
    elide: wrapMode === Text.NoWrap ? Text.ElideRight : Text.ElideNone
    lineHeight: wrapMode === Text.NoWrap ? 1 : 1.2
    Behavior on color { enabled: Look.fades; ColorAnimation { duration: 140 } }
}
