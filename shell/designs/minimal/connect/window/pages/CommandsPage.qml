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

// Commands: the ones the device offers to run on itself (set up in KDE
// Connect on the device), each with Run.
//   device
Column {
    id: root

    property var device: null
    readonly property bool on: (device?.reachable ?? false) && (device?.can?.commands ?? false)
    readonly property var list: device?.commands ?? []

    spacing: Look.space.md

    PageCard {
        width: root.width
        icon: "terminal"
        title: "Commands on " + (root.device?.name ?? "")
        Repeater {
            model: root.list
            Item {
                required property var modelData
                Layout.fillWidth: true
                implicitHeight: Look.control.md
                Label {
                    anchors.left: parent.left
                    anchors.right: run.left
                    anchors.rightMargin: Look.space.md
                    anchors.verticalCenter: parent.verticalCenter
                    elide: Text.ElideRight
                    text: parent.modelData.name
                }
                Button {
                    id: run
                    anchors.right: parent.right
                    anchors.verticalCenter: parent.verticalCenter
                    size: "sm"
                    kind: "tonal"
                    icon: "play_arrow"
                    text: "Run"
                    enabled: root.on
                    onClicked: Devices.act("run", parent.modelData.key)
                }
            }
        }
        Label {
            visible: root.list.length === 0
            Layout.fillWidth: true
            role: "bodySmall"
            color: Theme.onSurfaceVariant
            wrapMode: Text.Wrap
            text: root.device?.reachable ? "None set up: add them in KDE Connect on the device (Run command)." : "Its commands show while it is in reach."
        }
    }
}
