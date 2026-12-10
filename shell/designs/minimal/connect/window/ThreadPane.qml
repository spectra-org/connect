import QtQuick
import "../../../../core"
import "../../../../modules/connect"
import "../../../../modules/connect/sms.js" as Sms
import "../.."
import "../../blocks"
import ".."

// The right pane (PS1): who, the thread (day separators, newest at the
// bottom; scrolling up asks the phone for older ones), the compose field.
// A new message (Ctrl+N) asks for the numbers first.
//   narrow: one pane (a back arrow); compose, toField; leave(), back()
FocusScope {
    id: root

    property bool narrow: false
    readonly property alias compose: compose
    readonly property alias toField: to
    signal leave
    signal back

    readonly property var current: Messages.current
    readonly property string number: (current?.newest?.addresses ?? []).join(", ")

    Rectangle {
        anchors.fill: parent
        color: Theme.surface
    }

    Item {
        id: head
        width: parent.width
        height: ConnectLook.header
        visible: Messages.selected >= 0 || Messages.composing
        Row {
            anchors.left: parent.left
            anchors.leftMargin: root.narrow ? Look.space.sm : ConnectLook.pad
            anchors.verticalCenter: parent.verticalCenter
            spacing: Look.space.md
            IconButton {
                visible: root.narrow
                anchors.verticalCenter: parent.verticalCenter
                size: "sm"
                kind: "plain"
                icon: "arrow_back"
                accessibleName: "Back"
                onClicked: root.back()
            }
            Avatar {
                visible: !Messages.composing
                anchors.verticalCenter: parent.verticalCenter
                size: ConnectLook.avatarSmall
                name: Messages.currentTitle
            }
            Column {
                anchors.verticalCenter: parent.verticalCenter
                Label {
                    role: "bodyStrong"
                    text: Messages.currentTitle
                }
                Label {
                    visible: !Messages.composing && root.number !== "" && root.number !== Messages.currentTitle
                    role: "bodySmall"
                    color: Theme.onSurfaceVariant
                    text: root.number
                }
            }
        }
        Rectangle {
            anchors.bottom: parent.bottom
            width: parent.width
            height: Look.stroke.hairline
            color: Theme.surfaceContainerHigh
        }
    }

    Field {
        id: to
        visible: Messages.composing
        anchors.top: head.bottom
        anchors.topMargin: Look.space.md
        anchors.left: parent.left
        anchors.leftMargin: ConnectLook.pad
        anchors.right: parent.right
        anchors.rightMargin: ConnectLook.pad
        height: Look.control.md
        icon: "person"
        placeholder: "To: numbers, separated by commas"
        onTextChanged: Messages.to = text
        // A new message starts empty (or with the numbers it was given).
        onVisibleChanged: {
            if (visible)
                text = Messages.to;
        }
        onAccepted: compose.input.forceActiveFocus()
        onKeyPressed: e => {
            if (e.key === Qt.Key_Escape) {
                e.accepted = true;
                root.leave();
            }
        }
    }

    StyledListView {
        id: thread
        anchors.top: Messages.composing ? to.bottom : head.bottom
        anchors.bottom: compose.top
        anchors.left: parent.left
        anchors.right: parent.right
        anchors.leftMargin: ConnectLook.threadPad
        anchors.rightMargin: ConnectLook.threadPad
        visible: head.visible
        clip: true
        spacing: Look.space.sm
        topMargin: Look.space.sm
        bottomMargin: Look.space.lg
        verticalLayoutDirection: ListView.BottomToTop
        // Newest first, so the thread sits at the bottom and older ones
        // come in at the top.
        model: {
            const rows = Messages.thread.slice().reverse();
            const pend = Messages.threadPending.map(p => ({
                        kind: "pending",
                        m: p,
                        last: true
                    }));
            return pend.reverse().concat(rows);
        }
        onAtYBeginningChanged: {
            if (atYBeginning && count > 0 && contentHeight > height)
                Messages.older();
        }
        delegate: Item {
            id: rowItem
            required property var modelData
            width: ListView.view.width
            height: modelData.kind === "day" ? dayLabel.implicitHeight + Look.space.sm : bubble.implicitHeight
            Label {
                id: dayLabel
                visible: rowItem.modelData.kind === "day"
                anchors.horizontalCenter: parent.horizontalCenter
                anchors.bottom: parent.bottom
                role: "bodySmall"
                color: Theme.outline
                text: rowItem.modelData.text ?? ""
            }
            Bubble {
                id: bubble
                visible: rowItem.modelData.kind !== "day"
                width: parent.width
                maxWidth: parent.width * ConnectLook.bubbleShare
                m: rowItem.modelData.m ?? null
                last: rowItem.modelData.last ?? true
                pending: rowItem.modelData.kind === "pending"
                onRetry: Messages.retry(rowItem.modelData.m.seq)
            }
        }
    }

    Compose {
        id: compose
        visible: head.visible
        anchors.bottom: parent.bottom
        anchors.left: parent.left
        anchors.right: parent.right
        placeholder: Messages.composing ? "Message" : "Message " + (Messages.currentTitle.split(/[ ,]/)[0] ?? "")
        onLeave: root.leave()
    }

    Column {
        anchors.centerIn: parent
        visible: !head.visible
        spacing: Look.space.sm
        Icon {
            anchors.horizontalCenter: parent.horizontalCenter
            name: "sms"
            size: Look.icon.xl
            color: Theme.outline
        }
        Label {
            anchors.horizontalCenter: parent.horizontalCenter
            role: "body"
            color: Theme.onSurfaceVariant
            text: {
                if (!Messages.available)
                    return "KDE Connect (kdeconnectd) is not running";
                if (Messages.device === "")
                    return "No paired phone (pair it in the KDE Connect app)";
                if (!Messages.deviceInfo?.can?.sms)
                    return Messages.deviceInfo.name + (Messages.deviceInfo.reachable ? " has SMS off in KDE Connect" : " is not in reach");
                return "Pick a conversation, or Ctrl+N for a new one";
            }
        }
    }
}
