import QtQuick
import "../../../../core"
import "../../../../modules/connect/sms.js" as Sms
import "../.."
import "../../blocks"
import ".."

// One message (PS1): received on surfaceContainerHigh at the left, ours on
// primaryContainer at the right, at most ConnectLook.bubbleShare of the
// thread wide. The last of a run shows its time (and for ours whether it
// went); MMS parts show as placeholders (not fetched yet).
//   m: the message (or a pending one: {text, error, date}); last; pending;
//   maxWidth; retry()
Item {
    id: root

    property var m: null
    property bool last: true
    property bool pending: false
    property real maxWidth: 400
    readonly property bool mine: pending || !Sms.incoming(m)
    readonly property string body: pending ? (m?.text ?? "") : (m?.body ?? "")
    readonly property var parts: pending ? [] : (m?.attachments ?? [])
    readonly property string note: {
        if (!last || !m)
            return "";
        const t = Sms.clock(m?.date ?? 0);
        if (pending)
            return m.error !== "" ? "Not sent: " + m.error + " · click to retry" : t + " · sending…";
        if (!mine)
            return t;
        switch (m.kind) {
        case "outbox":
        case "queued":
            return t + " · sending…";
        case "failed":
            return t + " · not sent";
        default:
            return t;
        }
    }
    signal retry

    implicitHeight: bubble.height

    Rectangle {
        id: bubble
        anchors.right: root.mine ? parent.right : undefined
        anchors.left: root.mine ? undefined : parent.left
        width: Math.min(root.maxWidth, Math.max(col.implicitW, noteLabel.implicitWidth) + 2 * Look.space.md)
        height: col.height + 2 * Look.space.sm
        radius: ConnectLook.bubbleRadius
        color: root.pending && root.m?.error !== "" ? Theme.errorContainer : root.mine ? Theme.primaryContainer : Theme.surfaceContainerHigh

        Column {
            id: col
            readonly property real implicitW: Math.max(bodyText.visible ? bodyText.implicitWidth : 0, partsRow.implicitWidth)
            x: Look.space.md
            y: Look.space.sm
            width: parent.width - 2 * Look.space.md
            spacing: Look.space.xs
            Row {
                id: partsRow
                visible: root.parts.length > 0
                spacing: Look.space.xs
                Repeater {
                    model: root.parts
                    Rectangle {
                        required property var modelData
                        width: Look.ringSize
                        height: Look.control.lg
                        radius: Look.radiusSmall
                        color: Theme.surfaceContainerHighest
                        Row {
                            anchors.centerIn: parent
                            spacing: Look.space.xs
                            Icon {
                                anchors.verticalCenter: parent.verticalCenter
                                name: (modelData.mime ?? "").startsWith("image/") ? "image" : (modelData.mime ?? "").startsWith("video/") ? "movie" : "attach_file"
                                size: Look.icon.md
                                color: Theme.onSurfaceVariant
                            }
                            Label {
                                anchors.verticalCenter: parent.verticalCenter
                                role: "caption"
                                color: Theme.onSurfaceVariant
                                text: (modelData.mime ?? "").startsWith("image/") ? "Picture" : (modelData.mime ?? "").startsWith("video/") ? "Video" : "File"
                            }
                        }
                    }
                }
            }
            Label {
                id: bodyText
                visible: root.body !== ""
                width: parent.width
                role: "body"
                paragraph: true
                wrapMode: Text.Wrap
                text: root.body
            }
            Label {
                id: noteLabel
                visible: root.note !== ""
                width: parent.width
                horizontalAlignment: Text.AlignRight
                role: "caption"
                color: root.pending && root.m?.error !== "" ? Theme.error : Theme.outline
                text: root.note
            }
        }
        MouseArea {
            anchors.fill: parent
            enabled: root.pending && root.m?.error !== ""
            cursorShape: Qt.PointingHandCursor
            onClicked: root.retry()
        }
    }
}
