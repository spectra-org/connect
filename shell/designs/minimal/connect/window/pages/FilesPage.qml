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

// Files: its storage roots open in Files ("Browse in Files": kdeconnectd
// mounts it, Files lists it under Places), and Send file (the desktop's
// file chooser through the portal). No second file browser here.
//   device
Column {
    id: root

    property var device: null
    readonly property bool on: device?.reachable ?? false
    readonly property var o: D.offers(device)

    spacing: Look.space.md

    PageCard {
        visible: root.o.browse ?? false
        width: root.width
        icon: "folder"
        title: "Storage"
        Repeater {
            model: (root.device?.storage?.dirs?.length ?? 0) > 0 ? root.device.storage.dirs : [
                {
                    name: "Its storage",
                    path: ""
                }
            ]
            Item {
                required property var modelData
                Layout.fillWidth: true
                implicitHeight: Look.control.md
                Icon {
                    id: ic
                    anchors.verticalCenter: parent.verticalCenter
                    name: /sd/i.test(parent.modelData.name) ? "sd_card" : "smartphone"
                    color: Theme.onSurfaceVariant
                }
                Label {
                    anchors.left: ic.right
                    anchors.leftMargin: Look.space.md
                    anchors.verticalCenter: parent.verticalCenter
                    text: parent.modelData.name
                }
                Button {
                    anchors.right: parent.right
                    anchors.verticalCenter: parent.verticalCenter
                    size: "sm"
                    kind: "tonal"
                    icon: "open_in_new"
                    text: "Browse in Files"
                    enabled: root.on
                    onClicked: Devices.action("browse")
                }
            }
        }
        Label {
            visible: (root.device?.storage?.error ?? "") !== ""
            role: "bodySmall"
            color: Theme.error
            text: root.device?.storage?.error ?? ""
        }
    }
    PageCard {
        visible: root.o.share ?? false
        width: root.width
        icon: "upload_file"
        title: "Send"
        Label {
            Layout.fillWidth: true
            role: "bodySmall"
            color: Theme.onSurfaceVariant
            wrapMode: Text.Wrap
            text: "Pick files to send to " + (root.device?.name ?? "") + ", or \"Send to\" in Files' menu."
        }
        Button {
            text: "Send file…"
            icon: "upload_file"
            enabled: root.on
            onClicked: Devices.action("share")
        }
    }
    Label {
        visible: !(root.o.browse ?? false) && !(root.o.share ?? false)
        role: "body"
        color: Theme.onSurfaceVariant
        text: "This device shares no files with KDE Connect."
    }
}
