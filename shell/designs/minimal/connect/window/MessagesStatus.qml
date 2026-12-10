import QtQuick
import "../../../../core"
import "../../../../modules/connect"
import "../../../../modules/connect/sms.js" as Sms
import "../.."
import "../../blocks"
import ".."

// The status line (PS1): the phone and when it last synced (kdeconnectd's
// SMS sync is flaky: this says how fresh the list is), then the keys.
//   narrow: fewer keys
Item {
    id: root

    property bool narrow: false
    readonly property var d: Messages.deviceInfo

    implicitHeight: ConnectLook.status

    Rectangle {
        width: parent.width
        height: Look.stroke.hairline
        color: Theme.surfaceContainerHigh
    }
    Row {
        anchors.left: parent.left
        anchors.leftMargin: ConnectLook.pad
        anchors.verticalCenter: parent.verticalCenter
        spacing: Look.space.sm
        Icon {
            anchors.verticalCenter: parent.verticalCenter
            name: "smartphone"
            size: Look.icon.sm
            color: Theme.outline
        }
        Label {
            anchors.verticalCenter: parent.verticalCenter
            role: "bodySmall"
            color: Theme.outline
            text: !root.d ? (Messages.available ? "no phone" : "KDE Connect not running") : root.d.name + " · " + (root.d.reachable ? Sms.ago(Messages.synced, Messages.now) : "not in reach")
        }
    }
    Row {
        anchors.right: parent.right
        anchors.rightMargin: ConnectLook.pad
        anchors.verticalCenter: parent.verticalCenter
        spacing: Look.space.md
        Repeater {
            model: root.narrow ? [[["j", "k"], "conversations"], [["i"], "write"]] : [[["/"], "search"], [["j", "k"], "conversations"], [["i"], "write"], [["Ctrl", "N"], "new"]]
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
