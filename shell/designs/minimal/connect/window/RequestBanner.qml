import QtQuick
import Quickshell
import "../../../../core"
import "../../../../modules/connect"
import "../../../../modules/connect/devices.js" as D
import "../.."
import "../../blocks"
import ".."
import "pages"

// A pairing request from another device, over any page: its name, the key,
// Accept / Reject.
//   device
Rectangle {
    id: root

    property var device: null

    implicitHeight: Look.control.lg + Look.space.md
    radius: Look.radiusSmall
    color: Theme.primaryContainer

    Icon {
        id: ic
        x: Look.space.md
        anchors.verticalCenter: parent.verticalCenter
        name: D.glyph(root.device)
        color: Theme.onPrimaryContainer
    }
    Label {
        anchors.left: ic.right
        anchors.leftMargin: Look.space.md
        anchors.right: buttons.left
        anchors.rightMargin: Look.space.md
        anchors.verticalCenter: parent.verticalCenter
        color: Theme.onPrimaryContainer
        elide: Text.ElideRight
        text: (root.device?.name ?? "") + " wants to pair" + (root.device?.key ? " · key " + D.key(root.device) : "")
    }
    Row {
        id: buttons
        anchors.right: parent.right
        anchors.rightMargin: Look.space.md
        anchors.verticalCenter: parent.verticalCenter
        spacing: Look.space.sm
        Button {
            size: "sm"
            text: "Accept"
            onClicked: Devices.answer(root.device.id, true)
        }
        Button {
            size: "sm"
            kind: "tonal"
            text: "Reject"
            onClicked: Devices.answer(root.device.id, false)
        }
    }
}
