import QtQuick
import Kalibre
import "../parts"

Page {
    id: me
    property var b: null
    property bool looking: false
    property string busy: ""
    function look(far) { looking = far; Bus.call("system", "bluetooth", { look: far }, (r, wrong) => { looking = false; if (wrong !== undefined) settings.say({ wrong: wrong }); else { b = r; if (!far && r.there) look(true) } }) }
    Component.onCompleted: look(false)
    Hint { text: !me.b ? "Looking…" : !me.b.there ? "This computer has no Bluetooth. An adapter works as soon as it’s plugged in." : "Put the device in pairing mode and it appears here. Bluetooth sound arrives late, often by 150 ms or more: use a cable to play or record." }
    Press { visible: !!me.b && me.b.there; enabled: !me.looking; label: me.looking ? "Looking…" : "Look Again"; onPressed: me.look(true) }
    Rows {
        Repeater {
            model: me.b ? me.b.found : []
            Row2 {
                required property var modelData
                width: parent.width; height: Look.px(46); title: modelData.name; icon: "bluetooth"; on: modelData.on
                under: me.busy === modelData.address ? "Connecting…" : modelData.on ? "Connected" : modelData.paired ? "Known" : "New"
                Press { label: modelData.on ? "Disconnect" : "Connect"; enabled: !me.busy
                    onPressed: { me.busy = modelData.address; Bus.call("system", "bluetooth_join", { address: modelData.address, on: !modelData.on }, (r, wrong) => { me.busy = ""; if (wrong !== undefined) me.settings.say({ wrong: wrong }); me.look(false) }) } }
            }
        }
    }
}
