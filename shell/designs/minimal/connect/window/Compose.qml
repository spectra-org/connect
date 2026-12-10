import QtQuick
import "../../../../core"
import "../../../../modules/connect"
import "../.."
import "../../blocks"
import ".."

// The compose field (PS1): a pill that grows with its lines, and send.
// Enter sends, Shift+Enter starts a new line, Esc leaves the field.
//   placeholder; input (the TextEdit); leave(): back to the view
Item {
    id: root

    property string placeholder: "Message"
    readonly property alias input: edit
    signal leave

    implicitHeight: frame.height + ConnectLook.pad

    function send(): void {
        if (Messages.send(edit.text))
            edit.text = "";
    }

    Rectangle {
        id: frame
        anchors.left: parent.left
        anchors.leftMargin: ConnectLook.pad
        anchors.right: sendButton.left
        anchors.rightMargin: Look.space.sm
        anchors.top: parent.top
        height: Math.max(Look.control.md, Math.min(edit.contentHeight, edit.font.pixelSize * Look.lineHeight * 6) + 2 * Look.space.sm + Look.space.xs)
        radius: Math.min(Look.radiusFull, height / 2)
        color: Theme.surfaceContainerHigh
        border.width: edit.activeFocus ? Look.stroke.ring : 0
        border.color: Theme.primary

        StyledFlickable {
            id: flick
            anchors.fill: parent
            anchors.leftMargin: ConnectLook.pad
            anchors.rightMargin: ConnectLook.pad
            anchors.topMargin: Look.space.sm
            anchors.bottomMargin: Look.space.sm
            contentHeight: edit.contentHeight
            clip: true
            interactive: false
            contentY: Math.max(0, edit.cursorRectangle.y + edit.cursorRectangle.height - height)

            TextEdit {
                id: edit
                width: flick.width
                y: Math.max(0, (flick.height - contentHeight) / 2)
                wrapMode: TextEdit.Wrap
                textFormat: TextEdit.PlainText
                color: Theme.onSurface
                selectionColor: Theme.primaryContainer
                font.family: Look.fontFamily
                font.pixelSize: Look.type.body.size
                Keys.onPressed: e => {
                    if ((e.key === Qt.Key_Return || e.key === Qt.Key_Enter) && !(e.modifiers & Qt.ShiftModifier)) {
                        e.accepted = true;
                        root.send();
                    } else if (e.key === Qt.Key_Escape) {
                        e.accepted = true;
                        root.leave();
                    }
                }
            }
        }
        Label {
            anchors.left: parent.left
            anchors.leftMargin: ConnectLook.pad
            anchors.verticalCenter: parent.verticalCenter
            visible: edit.text === "" && !edit.preeditText
            role: "body"
            color: Theme.outline
            text: root.placeholder
        }
        MouseArea {
            anchors.fill: parent
            cursorShape: Qt.IBeamCursor
            onClicked: edit.forceActiveFocus()
            visible: !edit.activeFocus
        }
    }
    IconButton {
        id: sendButton
        anchors.right: parent.right
        anchors.rightMargin: ConnectLook.pad
        anchors.bottom: frame.bottom
        kind: "filled"
        icon: "send"
        accessibleName: "Send"
        enabled: edit.text.trim() !== ""
        onClicked: root.send()
    }
}
