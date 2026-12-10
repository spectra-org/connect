import QtQuick
import "../../../../core"
import "../../../../modules/connect"
import "../.."
import "../../blocks"
import ".."

// The left pane (PS1): the search pill and "new message", then the
// conversations. `/` focuses the search; Enter or Down goes back to the
// list, Esc clears it.
//   searchField: the search's Field (focused by `/`); leave(): back to the view
FocusScope {
    id: root

    readonly property alias searchField: search
    signal leave

    Item {
        id: head
        width: parent.width
        height: ConnectLook.header
        Field {
            id: search
            anchors.left: parent.left
            anchors.leftMargin: Look.space.md
            anchors.right: newButton.left
            anchors.rightMargin: Look.space.sm
            anchors.verticalCenter: parent.verticalCenter
            height: Look.control.sm
            icon: "search"
            placeholder: "Search"
            ring: true
            onTextChanged: Messages.search = text
            onAccepted: {
                if (Messages.list.length > 0)
                    Messages.open(Messages.list[0].thread);
                root.leave();
            }
            onKeyPressed: e => {
                if (e.key === Qt.Key_Escape) {
                    e.accepted = true;
                    text = "";
                    root.leave();
                } else if (e.key === Qt.Key_Down) {
                    e.accepted = true;
                    root.leave();
                }
            }
        }
        IconButton {
            id: newButton
            anchors.right: parent.right
            anchors.rightMargin: Look.space.md
            anchors.verticalCenter: parent.verticalCenter
            size: "sm"
            kind: "plain"
            icon: "edit_square"
            accessibleName: "New message"
            onClicked: Messages.startNew()
        }
    }

    StyledListView {
        id: list
        anchors.top: head.bottom
        anchors.bottom: parent.bottom
        anchors.left: parent.left
        anchors.right: parent.right
        anchors.leftMargin: Look.space.sm
        anchors.rightMargin: Look.space.sm
        topMargin: Look.space.xs
        bottomMargin: Look.space.sm
        clip: true
        spacing: Look.stroke.ring
        model: Messages.list
        currentIndex: Messages.cursor
        highlightFollowsCurrentItem: false
        onCurrentIndexChanged: {
            if (currentIndex >= 0)
                positionViewAtIndex(currentIndex, ListView.Contain);
        }
        delegate: ConversationRow {
            required property var modelData
            required property int index
            width: ListView.view.width
            item: modelData
            selected: index === Messages.cursor
            now: Messages.now
            onClicked: Messages.open(modelData.thread)
        }
    }
    Label {
        anchors.centerIn: list
        visible: list.count === 0 && Messages.device !== ""
        role: "bodySmall"
        color: Theme.outline
        text: Messages.search !== "" ? "Nothing matches" : "No conversations yet"
    }
}
