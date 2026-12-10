import QtQuick
import "../../../../core"
import "../../../../modules/connect"
import "../.."
import ".."

// PS1: the conversations at the left, the open thread at the right, the
// status line below; under ConnectLook.narrow one pane (the list, then the
// thread with a back arrow). Keys while no field has the focus: j/k or the
// arrows move through the conversations, g/G the first/last, `/` searches,
// i or Enter writes, Ctrl+N starts a new message, r asks the phone again;
// Esc clears the search, leaves a new message, goes back (narrow), else
// closes the window.
FocusScope {
    id: root

    readonly property bool narrow: width < ConnectLook.narrow
    readonly property bool inThread: Messages.selected >= 0 || Messages.composing

    function write(): void {
        if (Messages.composing && Messages.to.trim() === "")
            pane.toField.forceActiveFocus();
        else if (inThread)
            pane.compose.input.forceActiveFocus();
    }
    function back(): void {
        Messages.composing = false;
        Messages.selected = -1;
        keys.forceActiveFocus();
    }

    Item {
        id: keys
        anchors.fill: parent
        focus: true
        Keys.onPressed: e => {
            const ctrl = e.modifiers & Qt.ControlModifier;
            if (ctrl && e.key === Qt.Key_N) {
                Messages.startNew();
                Qt.callLater(root.write);
            } else if (ctrl) {
                return;
            } else if (e.key === Qt.Key_J || e.key === Qt.Key_Down) {
                Messages.move(1);
            } else if (e.key === Qt.Key_K || e.key === Qt.Key_Up) {
                Messages.move(-1);
            } else if (e.text === "g") {
                Messages.move(-Messages.list.length);
            } else if (e.text === "G") {
                Messages.move(Messages.list.length);
            } else if (e.text === "/") {
                if (root.narrow)
                    root.back();
                list.searchField.forceActiveFocus();
            } else if (e.key === Qt.Key_I || e.key === Qt.Key_Return || e.key === Qt.Key_Enter || e.key === Qt.Key_L) {
                root.write();
            } else if (e.key === Qt.Key_R) {
                Messages.refresh();
            } else if (e.key === Qt.Key_Escape && Messages.search !== "") {
                list.searchField.text = "";
            } else if (e.key === Qt.Key_Escape && (Messages.composing || (root.narrow && root.inThread))) {
                root.back();
            } else {
                return;
            }
            e.accepted = true;
        }
    }

    ConversationList {
        id: list
        visible: !root.narrow || !root.inThread
        anchors.left: parent.left
        anchors.top: parent.top
        anchors.bottom: status.top
        width: root.narrow ? parent.width : ConnectLook.listWidth
        onLeave: keys.forceActiveFocus()
    }
    Rectangle {
        visible: !root.narrow
        anchors.left: list.right
        anchors.top: parent.top
        anchors.bottom: status.top
        width: Look.stroke.hairline
        color: Theme.surfaceContainerHigh
    }
    ThreadPane {
        id: pane
        visible: !root.narrow || root.inThread
        anchors.left: root.narrow ? parent.left : list.right
        anchors.leftMargin: root.narrow ? 0 : Look.stroke.hairline
        anchors.right: parent.right
        anchors.top: parent.top
        anchors.bottom: status.top
        narrow: root.narrow
        onLeave: keys.forceActiveFocus()
        onBack: root.back()
    }
    MessagesStatus {
        id: status
        anchors.left: parent.left
        anchors.right: parent.right
        anchors.bottom: parent.bottom
        narrow: root.narrow
    }
}
