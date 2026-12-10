import QtQuick
import "../../../../core"
import "../../../../modules/connect/sms.js" as Sms
import "../.."
import "../../blocks"
import ".."

// A contact's round avatar: the name's initials on a colour of its own
// (one of ConnectLook.avatarColors, by the name), "#" for a bare number.
//   name, size
Rectangle {
    id: root

    property string name: ""
    property int size: ConnectLook.avatar
    readonly property string letters: Sms.initials(name)

    width: size
    height: size
    radius: Look.radiusFull
    color: letters === "#" ? Theme.surfaceContainerHighest : ConnectLook.avatarColors[Sms.hue(name, ConnectLook.avatarColors.length)]

    Label {
        anchors.centerIn: parent
        role: root.size > ConnectLook.avatarSmall ? "title" : "bodyStrong"
        color: root.letters === "#" ? Theme.onSurface : Look.onColour(root.color)
        text: root.letters
    }
}
