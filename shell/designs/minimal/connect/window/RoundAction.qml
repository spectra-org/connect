import QtQuick
import "../../../../core"
import "../../../../modules/connect"
import "../../../../modules/connect/devices.js" as D
import "../.."
import "../../blocks"
import ".."

// An action: a round tonal button with its name under it (Overview's and
// the menu's strip).
//   icon, text, enabled; clicked()
Column {
    id: root

    property string icon: ""
    property string text: ""
    signal clicked

    width: Math.max(Look.control.lg, name.implicitWidth)
    spacing: Look.space.xs
    opacity: enabled ? 1 : 0.4

    IconButton {
        anchors.horizontalCenter: parent.horizontalCenter
        size: "lg"
        kind: "tonal"
        icon: root.icon
        enabled: root.enabled
        accessibleName: root.text
        onClicked: root.clicked()
    }
    Label {
        id: name
        anchors.horizontalCenter: parent.horizontalCenter
        role: "label"
        color: Theme.onSurfaceVariant
        text: root.text
    }
}
