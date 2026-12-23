import QtQuick
import Kalibre

// A sunken list as tall as what's in it.
Rectangle {
    default property alias inside: col.data
    width: parent ? parent.width : 0
    height: visible ? col.implicitHeight + Look.px(8) : 0
    visible: col.implicitHeight > 0
    radius: Look.px(6)
    color: Look.sunken
    Column { id: col; x: Look.px(4); y: Look.px(4); width: parent.width - Look.px(8) }
}
