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

// Settings: the main device switch (kept by the service; off while
// [connect] devices sets the order), the device's KDE Connect plugins (kdeconnectd's per-device
// plugin config), its name (its own: set on the device), the key, Unpair.
//   device
Column {
    id: root

    property var device: null

    spacing: Look.space.md

    PageCard {
        width: root.width
        icon: "star"
        title: "Main device"
        Item {
            Layout.fillWidth: true
            implicitHeight: Look.control.md
            Label {
                anchors.left: parent.left
                anchors.right: mainSwitch.left
                anchors.rightMargin: Look.space.md
                anchors.verticalCenter: parent.verticalCenter
                elide: Text.ElideRight
                text: Devices.state?.order_set ? "Set in config" : root.device?.main ? "This is the main device" : "Make it the main device"
            }
            Switch {
                id: mainSwitch
                anchors.right: parent.right
                anchors.verticalCenter: parent.verticalCenter
                enabled: !Devices.state?.order_set
                checked: root.device?.main === true
                accessibleName: "Main device"
                onToggled: Devices.setMain(!(root.device?.main === true))
            }
        }
        Label {
            Layout.fillWidth: true
            role: "bodySmall"
            color: Theme.onSurfaceVariant
            wrapMode: Text.Wrap
            text: Devices.state?.order_set ? "[connect] devices sets the order of the devices." : "First in the menu, the lock and here, and the default while in reach. One at a time."
        }
    }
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
