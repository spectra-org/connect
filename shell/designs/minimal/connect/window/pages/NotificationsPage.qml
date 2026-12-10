import QtQuick
import QtQuick.Layouts
import Quickshell
import "../../../../../core"
import "../../../../../modules/connect"
import "../../../../../modules/connect/devices.js" as D
import "../../.."
import "../../../blocks"
import "../.."
import ".."

// Notifications: what the device forwarded and kdeconnectd still holds
// (dismissed ones on the device go). Which apps forward is set on the device.
//   device
Column {
    id: root

    property var device: null
    readonly property var list: Devices.notifications

    spacing: Look.space.md

    Repeater {
        model: root.list
        PageCard {
            id: note
            required property var modelData
            width: root.width
            icon: "notifications"
            title: modelData.app
            Label {
                visible: text !== ""
                Layout.fillWidth: true
                role: "bodyStrong"
                elide: Text.ElideRight
                text: note.modelData.title
            }
            Label {
                visible: text !== ""
                Layout.fillWidth: true
                role: "body"
                color: Theme.onSurfaceVariant
                wrapMode: Text.Wrap
                maximumLineCount: 3
                elide: Text.ElideRight
                text: note.modelData.text
            }
        }
    }
    Label {
        visible: root.list.length === 0
        width: root.width
        role: "body"
        color: Theme.onSurfaceVariant
        wrapMode: Text.Wrap
        text: !root.device?.reachable ? "Its notifications show while it is in reach." : !(root.device?.can?.notifications ?? false) ? "The notifications plugin is off (Settings)." : "Nothing forwarded right now. Which apps forward is set in KDE Connect on the device."
    }
}
