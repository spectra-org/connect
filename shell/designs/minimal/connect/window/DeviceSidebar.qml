import QtQuick
import "../../../../core"
import "../../../../modules/connect"
import "../../../../modules/connect/devices.js" as D
import "../.."
import "../../blocks"
import ".."

// CW1's sidebar: Paired (with charge), In reach, not paired, and "Pair a new
// device…" at the bottom; slim: the glyphs only.
//   slim
Item {
    id: root

    property bool slim: false

    StyledFlickable {
        anchors.fill: parent
        anchors.bottomMargin: add.height + Look.space.md
        contentHeight: col.height
        clip: true
        Column {
            id: col
            x: Look.space.sm
            width: parent.width - 2 * Look.space.sm
            spacing: Look.space.xs
            Repeater {
                model: [["Paired", Devices.paired], ["In reach, not paired", Devices.strangers]]
                Column {
                    id: group
                    required property var modelData
                    visible: modelData[1].length > 0
                    width: col.width
                    spacing: Look.space.xs
                    Label {
                        visible: !root.slim
                        leftPadding: Look.space.sm
                        topPadding: Look.space.md
                        bottomPadding: Look.space.xs
                        role: "label"
                        color: Theme.onSurfaceVariant
                        text: group.modelData[0]
                    }
                    Item {
                        visible: root.slim
                        width: 1
                        height: Look.space.sm
                    }
                    Repeater {
                        model: group.modelData[1]
                        SidebarRow {
                            required property var modelData
                            width: group.width
                            device: modelData
                            slim: root.slim
                            selected: !Devices.adding && Devices.device?.id === modelData.id
                            onClicked: Devices.select(modelData.id)
                        }
                    }
                }
            }
        }
    }
    SidebarRow {
        id: add
        anchors.bottom: parent.bottom
        anchors.bottomMargin: Look.space.sm
        x: Look.space.sm
        width: parent.width - 2 * Look.space.sm
        icon: "add_link"
        text: "Pair a new device…"
        slim: root.slim
        selected: Devices.adding
        onClicked: Devices.addNew()
    }
}
