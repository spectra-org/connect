import QtQuick
import "../../../../core"
import "../../../../modules/connect"
import "../../../../modules/connect/devices.js" as D
import "../.."
import "../../blocks"
import ".."

// The device's tabs (Messages only with SMS), with their number keys.
Row {
    id: root

    spacing: Look.space.xs

    Repeater {
        model: Devices.tabs
        Rectangle {
            id: tab
            required property var modelData
            required property int index
            readonly property bool on: Devices.shownPage === modelData[0]
            height: Look.control.sm
            width: inner.implicitWidth + 2 * Look.space.md
            radius: Look.radiusFull
            color: on ? Theme.secondaryContainer : "transparent"
            Rectangle {
                anchors.fill: parent
                radius: parent.radius
                color: Theme.onSurface
                opacity: area.containsMouse && !tab.on ? Look.stateLayer.hover : 0
            }
            Row {
                id: inner
                anchors.centerIn: parent
                spacing: Look.space.xs
                Icon {
                    anchors.verticalCenter: parent.verticalCenter
                    name: tab.modelData[1]
                    size: Look.icon.sm
                    filled: tab.on
                    color: tab.on ? Theme.onSecondaryContainer : Theme.onSurfaceVariant
                }
                Label {
                    anchors.verticalCenter: parent.verticalCenter
                    role: "label"
                    color: tab.on ? Theme.onSecondaryContainer : Theme.onSurfaceVariant
                    text: tab.modelData[2]
                }
            }
            MouseArea {
                id: area
                anchors.fill: parent
                hoverEnabled: true
                cursorShape: Qt.PointingHandCursor
                onClicked: Devices.page = tab.modelData[0]
            }
            Accessible.role: Accessible.PageTab
            Accessible.name: modelData[2]
        }
    }
}
