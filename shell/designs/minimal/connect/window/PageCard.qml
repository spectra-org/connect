import QtQuick
import "../../../../core"
import "../../../../modules/connect"
import "../../../../modules/connect/devices.js" as D
import "../.."
import "../../blocks"
import ".."

// A titled card on a device page: a glyph and a title, then its parts
// (Card's column).
//   icon, title; (Card props)
Card {
    id: root

    property string icon: ""
    property string title: ""

    level: "high"
    bordered: false

    Row {
        spacing: Look.space.sm
        Icon {
            anchors.verticalCenter: parent.verticalCenter
            name: root.icon
            size: Look.icon.sm
            color: Theme.onSurfaceVariant
        }
        Label {
            anchors.verticalCenter: parent.verticalCenter
            role: "label"
            color: Theme.onSurfaceVariant
            text: root.title
        }
    }
}
