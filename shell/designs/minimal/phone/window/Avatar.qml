import QtQuick
import "../../../../core"
import "../../../../modules/phone/sms.js" as Sms
import "../.."
import "../../blocks"
import ".."

// A contact's round avatar: the name's initials on a colour of its own
// (one of PhoneLook.avatarColors, by the name), "#" for a bare number.
//   name, size
Rectangle {
    id: root

    property string name: ""
    property int size: PhoneLook.avatar
    readonly property string letters: Sms.initials(name)

    width: size
    height: size
    radius: Look.radiusFull
    color: letters === "#" ? Theme.surfaceContainerHighest : PhoneLook.avatarColors[Sms.hue(name, PhoneLook.avatarColors.length)]

    Label {
        anchors.centerIn: parent
        role: root.size > PhoneLook.avatarSmall ? "title" : "bodyStrong"
        color: root.letters === "#" ? Theme.onSurface : Look.onColour(root.color)
        text: root.letters
    }
}
