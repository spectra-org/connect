import QtQuick
import Quickshell
import "../../../../core"
import "../../../../modules/connect"
import "../../../../modules/connect/devices.js" as D
import "../.."
import "../../blocks"
import ".."
import "pages"

// The window's status line: how many devices are in reach (or why none),
// the last error, then the keys.
Item {
    id: root

    readonly property int inReach: Devices.paired.filter(d => d.reachable).length

    implicitHeight: ConnectLook.status

    Rectangle {
        width: parent.width
        height: Look.stroke.hairline
        color: Theme.surfaceContainerHigh
    }
    Row {
        anchors.left: parent.left
        anchors.leftMargin: ConnectLook.pad
        anchors.right: keys.left
        anchors.verticalCenter: parent.verticalCenter
        spacing: Look.space.sm
        Icon {
            anchors.verticalCenter: parent.verticalCenter
            name: Devices.error !== "" ? "error" : "devices"
            size: Look.icon.sm
            color: Devices.error !== "" ? Theme.error : Theme.outline
        }
        Label {
            anchors.verticalCenter: parent.verticalCenter
            width: parent.width - Look.icon.sm - Look.space.sm
            role: "bodySmall"
            elide: Text.ElideRight
            color: Devices.error !== "" ? Theme.error : Theme.outline
            text: Devices.error !== "" ? Devices.error : !Devices.available ? "KDE Connect (kdeconnectd) is not running" : root.inReach + " in reach"
        }
    }
    Row {
        id: keys
        anchors.right: parent.right
        anchors.rightMargin: ConnectLook.pad
        anchors.verticalCenter: parent.verticalCenter
        spacing: Look.space.md
        Repeater {
            model: [[["j", "k"], "devices"], [["1", "6"], "tabs"], [["Esc"], "close"]]
            Row {
                id: hint
                required property var modelData
                anchors.verticalCenter: parent.verticalCenter
                spacing: Look.space.xs
                Repeater {
                    model: hint.modelData[0]
                    KeyCap {
                        required property string modelData
                        anchors.verticalCenter: parent.verticalCenter
                        text: modelData
                    }
                }
                Label {
                    anchors.verticalCenter: parent.verticalCenter
                    role: "bodySmall"
                    color: Theme.outline
                    text: hint.modelData[1]
                }
            }
        }
    }
}
