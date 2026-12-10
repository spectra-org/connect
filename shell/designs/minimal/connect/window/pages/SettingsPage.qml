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

// Settings: the device's KDE Connect plugins (kdeconnectd's per-device
// plugin config), its name (its own: set on the device), the key, Unpair.
//   device
Column {
    id: root

    property var device: null

    spacing: Look.space.md

    PageCard {
        width: root.width
        icon: "extension"
        title: "Plugins (kdeconnectd, this device)"
        Repeater {
            model: Devices.plugins
            Item {
                id: row
                required property var modelData
                Layout.fillWidth: true
                implicitHeight: Look.control.md
                Label {
                    anchors.left: parent.left
                    anchors.verticalCenter: parent.verticalCenter
                    text: row.modelData.name
                }
                Switch {
                    anchors.right: parent.right
                    anchors.verticalCenter: parent.verticalCenter
                    checked: row.modelData.enabled
                    accessibleName: row.modelData.name
                    onToggled: Devices.setPlugin(row.modelData.id, !row.modelData.enabled)
                }
            }
        }
        Label {
            visible: Devices.plugins.length === 0
            Layout.fillWidth: true
            role: "bodySmall"
            color: Theme.onSurfaceVariant
            wrapMode: Text.Wrap
            text: (root.device?.supported?.length ?? 0) === 0 ? "Its plugins show once it was in reach." : "Asking kdeconnectd…"
        }
    }
    PageCard {
        width: root.width
        icon: "badge"
        title: "Name"
        Label {
            text: root.device?.name ?? ""
        }
        Label {
            role: "bodySmall"
            color: Theme.onSurfaceVariant
            text: "The device's own name: set it on the device."
        }
    }
    PageCard {
        width: root.width
        icon: "key"
        title: "Pairing"
        Item {
            Layout.fillWidth: true
            implicitHeight: Look.control.md
            Label {
                anchors.left: parent.left
                anchors.verticalCenter: parent.verticalCenter
                text: root.device?.key ? "Key " + D.key(root.device) : "Paired"
            }
            Button {
                anchors.right: parent.right
                anchors.verticalCenter: parent.verticalCenter
                size: "sm"
                kind: "tonal"
                icon: "link_off"
                text: "Unpair"
                onClicked: Devices.unpair()
            }
        }
    }
}
