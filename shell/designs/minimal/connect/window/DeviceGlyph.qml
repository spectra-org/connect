import QtQuick
import "../../../../core"
import "../../../../modules/connect"
import "../../../../modules/connect/devices.js" as D
import "../.."
import "../../blocks"
import ".."

// A device's kind glyph in a round tile, toned by its state.
//   device; size
Rectangle {
    id: root

    property var device: null
    property int size: ConnectLook.deviceGlyph

    width: size
    height: size
    radius: Look.radiusFull
    color: Theme.surfaceContainerHighest

    Icon {
        anchors.centerIn: parent
        name: D.glyph(root.device)
        size: root.size > Look.control.sm ? Look.icon.lg : Look.icon.md
        filled: root.device?.reachable ?? false
        color: ConnectLook.tone(root.device)
    }
}
