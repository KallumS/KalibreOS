import QtQuick
import Kalibre
import "../parts"

Page {
    id: me
    property var zones: ({ all: [] })
    property string layout: Desk.keyboard()
    readonly property var layouts: [["English (US)", "us"], ["English (UK)", "gb"], ["French", "fr"], ["German", "de"], ["Spanish", "es"], ["Italian", "it"], ["Portuguese", "pt"], ["Portuguese (Brazil)", "br"], ["Dutch", "nl"], ["Belgian", "be"], ["Swiss", "ch"], ["Swedish", "se"], ["Norwegian", "no"], ["Danish", "dk"], ["Finnish", "fi"], ["Polish", "pl"], ["Czech", "cz"], ["Hungarian", "hu"], ["Romanian", "ro"], ["Greek", "gr"], ["Turkish", "tr"], ["Ukrainian", "ua"], ["Russian", "ru"], ["Hebrew", "il"], ["Arabic", "ara"], ["Hindi", "in"], ["Japanese", "jp"], ["Korean", "kr"]]
    Component.onCompleted: ask("system", "zones", {}, r => zones = r)
    Part { text: "Keyboard"; topPadding: 0 }
    Tabs { width: parent.width; value: me.layout; choices: me.layouts.map(l => ({ label: l[0], value: l[1] })); onChosen: v => { me.layout = v; Desk.setKeyboard(v) } }
    Field { width: Look.px(320); hint: "Try it here" }
    Part { text: "Time Zone" }
    Field { id: find; width: Look.px(320); hint: "Search: London" }
    Rows {
        Repeater {
            model: me.zones.all.filter(n => find.text ? n.toLowerCase().replace(/_/g, " ").indexOf(find.text.toLowerCase()) >= 0 : n === me.zones.now).slice(0, 8)
            Row2 { required property string modelData; width: parent.width; title: modelData.split("/").reverse().join(", ").replace(/_/g, " "); on: modelData === me.zones.now; onPressed: me.ask("system", "set_zone", { zone: modelData }, () => { me.zones = Object.assign({}, me.zones, { now: modelData }); find.text = "" }) }
        }
    }
}
