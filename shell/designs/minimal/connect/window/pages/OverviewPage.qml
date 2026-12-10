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

// Overview: the actions (only what the device offers; off while away),
// the battery (the last known charge while away), the mobile network and
// the storage.
//   device
Column {
    id: root

    property var device: null
    readonly property bool on: device?.reachable ?? false

    spacing: Look.space.md

    PageCard {
        width: root.width
        icon: "bolt"
        title: root.on ? "Actions" : "Actions · when it is in reach"
        Row {
            spacing: Look.space.lg
            Repeater {
                model: D.actions(root.device)
                RoundAction {
                    required property var modelData
                    icon: modelData[1]
                    text: modelData[2]
                    enabled: root.on
                    onClicked: Devices.action(modelData[0])
                }
            }
        }
    }
    PageCard {
        id: bat
        readonly property var b: root.on ? root.device?.battery : root.device?.last_battery
        visible: b !== undefined && b !== null
        width: root.width
        icon: "battery_5_bar"
        title: "Battery"
        Label {
            role: "headline"
            tabular: true
            color: root.on ? (D.low(root.device) ? Theme.peach : Theme.onSurface) : Theme.outline
            text: root.on ? bat.b?.charge + " %" : "–"
        }
        Rectangle {
            visible: root.on
            Layout.fillWidth: true
            height: Look.space.sm
            radius: Look.radiusFull
            color: Theme.surfaceContainerHighest
            Rectangle {
                width: parent.width * Math.min(100, root.device?.battery?.charge ?? 0) / 100
                height: parent.height
                radius: parent.radius
                color: ConnectLook.tone(root.device)
            }
        }
        Label {
            role: "bodySmall"
            color: Theme.onSurfaceVariant
            text: root.on ? (D.charging(root.device) ? "Charging" : "On battery") : "Last known: " + (root.device?.last_battery?.charge ?? "?") + " %"
        }
    }
    PageCard {
        visible: root.on && (root.device?.network ?? null) !== null
        width: root.width
        icon: "signal_cellular_alt"
        title: "Mobile network"
        Label {
            role: "title"
            text: D.network(root.device)
        }
    }
    PageCard {
        visible: (root.device?.storage?.dirs?.length ?? 0) > 0
        width: root.width
        icon: "folder"
        title: "Storage"
        Repeater {
            model: root.device?.storage?.dirs ?? []
            Label {
                required property var modelData
                role: "body"
                text: modelData.name
            }
        }
    }
}
