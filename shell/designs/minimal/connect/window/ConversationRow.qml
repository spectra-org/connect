import QtQuick
import "../../../../core"
import "../../../../modules/connect/sms.js" as Sms
import "../.."
import "../../blocks"
import ".."

// One conversation in the list (PS1): avatar, name, time, the last line
// ("You: " for ours); unread ones in onSurface with a dot.
//   item: {thread, newest, title, unread}; selected; now; clicked()
Item {
    id: root

    property var item: null
    property bool selected: false
    property real now: Date.now()
    readonly property var m: item?.newest ?? null
    signal clicked

    height: ConnectLook.row

    Rectangle {
        anchors.fill: parent
        radius: Look.radiusNormal
        color: Theme.surfaceContainerHigh
        visible: root.selected
    }
    Rectangle {
        anchors.fill: parent
        radius: Look.radiusNormal
        color: Theme.onSurface
        opacity: area.pressed ? Look.stateLayer.press : area.containsMouse && !root.selected ? Look.stateLayer.hover : 0
    }
    Avatar {
        id: av
        x: Look.space.md
        anchors.verticalCenter: parent.verticalCenter
        name: root.item?.title ?? ""
    }
    Column {
        anchors.left: av.right
        anchors.leftMargin: Look.space.md
        anchors.right: dot.visible ? dot.left : parent.right
        anchors.rightMargin: Look.space.md
        anchors.verticalCenter: parent.verticalCenter
        Item {
            width: parent.width
            height: name.implicitHeight
            Label {
                id: name
                anchors.left: parent.left
                anchors.right: time.left
                anchors.rightMargin: Look.space.sm
                role: "bodyStrong"
                elide: Text.ElideRight
                text: root.item?.title ?? ""
            }
            Label {
                id: time
                anchors.right: parent.right
                role: "bodySmall"
                tabular: true
                color: Theme.outline
                text: root.m ? Sms.when(root.m.date, root.now) : ""
            }
        }
        Label {
            width: parent.width
            role: root.item?.unread ? "label" : "bodySmall"
            color: root.item?.unread ? Theme.onSurface : Theme.onSurfaceVariant
            elide: Text.ElideRight
            maximumLineCount: 1
            text: {
                const m = root.m;
                if (!m)
                    return "";
                const body = (m.body ?? "").replace(/\s+/g, " ");
                const text = body !== "" ? body : (m.attachments?.length ? "Picture" : "");
                return (Sms.incoming(m) ? "" : "You: ") + text;
            }
        }
    }
    Rectangle {
        id: dot
        visible: root.item?.unread ?? false
        anchors.right: parent.right
        anchors.rightMargin: Look.space.md
        anchors.verticalCenter: parent.verticalCenter
        width: ConnectLook.dot
        height: width
        radius: Look.radiusFull
        color: Theme.primary
    }
    MouseArea {
        id: area
        anchors.fill: parent
        hoverEnabled: true
        cursorShape: Qt.PointingHandCursor
        onClicked: root.clicked()
    }
}
