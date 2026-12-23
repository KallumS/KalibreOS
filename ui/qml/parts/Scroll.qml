import QtQuick
import Kalibre

// A scroll bar for a Flickable or ListView: a sunken track, a rounded thumb.
Item {
    id: me
    property Flickable of
    anchors { right: of.right; top: of.top; bottom: of.bottom }
    width: Look.px(10)
    visible: of.contentHeight > of.height + 1
    Rectangle {
        x: Look.px(2)
        width: Look.px(6); radius: width / 2
        height: Math.max(Look.px(28), me.height * me.of.height / Math.max(1, me.of.contentHeight))
        y: (me.height - height) * Math.max(0, Math.min(1, (me.of.contentY - me.of.originY) / Math.max(1, me.of.contentHeight - me.of.height)))
        color: drag.active || over.hovered ? Look.control : Look.scrollGrab
        HoverHandler { id: over }
        DragHandler {
            id: drag
            target: null
            property real from: 0
            onActiveChanged: from = me.of.contentY
            onTranslationChanged: me.of.contentY = Math.max(me.of.originY, Math.min(me.of.originY + me.of.contentHeight - me.of.height, from + translation.y * me.of.contentHeight / me.height))
        }
    }
}
