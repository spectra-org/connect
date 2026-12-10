import QtQuick
import "../../../../core"
import "../../../../modules/connect"
import "../../../../modules/connect/devices.js" as D
import "../.."
import "../../blocks"
import ".."

// The device page's header: the glyph, the name, the status (and the
// network), the charge.
//   device; now
Item {
    id: root

    property var device: null
    property real now: Date.now()
    readonly property var charge: D.charge(device)

    implicitHeight: ConnectLook.deviceGlyph + 2 * Look.space.lg

    DeviceGlyph {
        id: g
        anchors.left: parent.left
        anchors.verticalCenter: parent.verticalCenter
        device: root.device
    }
    Column {
        anchors.left: g.right
        anchors.leftMargin: Look.space.md
        anchors.right: pct.left
        anchors.rightMargin: Look.space.md
        anchors.verticalCenter: parent.verticalCenter
        Label {
            width: parent.width
            role: "title"
            elide: Text.ElideRight
            text: root.device?.name ?? ""
        }
        Label {
            width: parent.width
            role: "bodySmall"
            color: Theme.onSurfaceVariant
            elide: Text.ElideRight
            text: {
                const n = root.device?.reachable ? D.network(root.device) : "";
                return D.status(root.device, root.now) + (n ? " · " + n : "");
            }
        }
    }
    Label {
        id: pct
        anchors.right: parent.right
        anchors.verticalCenter: parent.verticalCenter
        role: "headline"
        tabular: true
        color: D.low(root.device) ? Theme.peach : Theme.onSurface
        text: root.charge !== null ? root.charge + " %" : ""
    }
}
