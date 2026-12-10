import QtQuick
import "../../../../core"
import "../../../../modules/connect"
import "../../../../modules/connect/devices.js" as D
import "../.."
import "../../blocks"
import ".."

// A sidebar row: the glyph, the name (an unread dot), the charge; slim: the
// glyph only.
//   device (null with icon/text: "Pair a new device…"); icon, text;
//   selected; slim; clicked()
ListRow {
    id: root

    property var device: null
    property string icon: ""
    property string text: device?.name ?? ""
    property bool slim: false
    readonly property var charge: D.charge(device)

    height: Look.control.lg
    Accessible.name: text

    DeviceGlyph {
        id: g
        visible: root.device !== null
        x: Look.space.sm
        anchors.verticalCenter: parent.verticalCenter
        device: root.device
        size: Look.control.sm
        opacity: root.device?.reachable ? 1 : 0.6
    }
    Icon {
        visible: root.device === null
        x: Look.space.sm + (Look.control.sm - Look.icon.md) / 2
        anchors.verticalCenter: parent.verticalCenter
        name: root.icon
        color: root.fgVariant
    }
    Label {
        id: name
        visible: !root.slim
        anchors.left: parent.left
        anchors.leftMargin: Look.space.sm + Look.control.sm + Look.space.md
        anchors.right: pct.left
        anchors.rightMargin: Look.space.sm
        anchors.verticalCenter: parent.verticalCenter
        role: root.device === null ? "bodyStrong" : "body"
        color: root.device && !root.device.reachable ? Theme.outline : root.fg
        elide: Text.ElideRight
        text: root.text
    }
    Rectangle {
        visible: (root.device?.unread ?? 0) > 0
        x: root.slim ? g.x + g.width - width : (pct.text === "" ? root.width - Look.space.md : pct.x - Look.space.sm) - width
        y: root.slim ? g.y : (parent.height - height) / 2
        width: ConnectLook.dot
        height: width
        radius: Look.radiusFull
        color: Theme.primary
    }
    Label {
        id: pct
        visible: !root.slim
        anchors.right: parent.right
        anchors.rightMargin: Look.space.md
        anchors.verticalCenter: parent.verticalCenter
        role: "bodySmall"
        tabular: true
        color: D.low(root.device) ? Theme.peach : Theme.onSurfaceVariant
        text: root.charge !== null ? root.charge + " %" : ""
    }
}
