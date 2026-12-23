import QtQuick
import Quickshell
import "../../../../core"
import "../../../../modules/connect"
import "../../../../modules/connect/devices.js" as D
import "../.."
import "../../blocks"
import ".."
import "pages"

// The Connect window's inside (CW1): the device sidebar, the device's page,
// a banner for each pairing request, the status line. Keys (besides the
// Messages page's own, which come first there): j/k devices, 1–6 tabs, Esc
// closes (the window's).
FocusScope {
    id: root

    readonly property bool slim: width < ConnectLook.sidebarNarrow
    // The strip above the page for the window's own buttons (none without them).
    readonly property real barHeight: controls.shown ? Look.control.md + 2 * Look.space.sm : 0

    Keys.onPressed: e => {
        if (e.modifiers & (Qt.ControlModifier | Qt.AltModifier))
            return;
        if (e.key === Qt.Key_J || e.key === Qt.Key_Down)
            Devices.move(1);
        else if (e.key === Qt.Key_K || e.key === Qt.Key_Up)
            Devices.move(-1);
        else if (e.key >= Qt.Key_1 && e.key <= Qt.Key_6)
            Devices.tab(e.key - Qt.Key_0);
        else
            return;
        e.accepted = true;
    }

    // The empty strip moves the window when the desktop draws no title bar.
    WindowDragArea {
        width: root.width
        height: Look.control.md + 2 * Look.space.sm
    }

    DeviceSidebar {
        id: side
        anchors.left: parent.left
        anchors.top: parent.top
        anchors.bottom: status.top
        width: root.slim ? ConnectLook.sidebarSlim : ConnectLook.sidebar
        slim: root.slim
    }
    Rectangle {
        anchors.left: side.right
        anchors.top: parent.top
        anchors.bottom: status.top
        width: Look.stroke.hairline
        color: Theme.surfaceContainerHigh
    }
    Column {
        id: banners
        anchors.left: side.right
        anchors.leftMargin: ConnectLook.threadPad
        anchors.right: parent.right
        anchors.rightMargin: ConnectLook.threadPad
        y: root.barHeight + (Devices.requests.length > 0 ? Look.space.md : 0)
        spacing: Look.space.sm
        Repeater {
            model: Devices.requests.filter(d => d.id !== Devices.device?.id)
            RequestBanner {
                required property var modelData
                width: banners.width
                device: modelData
            }
        }
    }
    // The window's own minimize, maximize and close.
    Item {
        x: root.width - Look.space.md - controls.width
        y: Look.space.sm
        width: controls.width
        height: Look.control.md
        WindowControls {
            id: controls
            anchors.verticalCenter: parent.verticalCenter
        }
    }
    DevicePage {
        id: page
        anchors.left: side.right
        anchors.leftMargin: Look.stroke.hairline
        anchors.right: parent.right
        anchors.top: banners.bottom
        anchors.bottom: status.top
        focus: true
    }
    WindowStatus {
        id: status
        visible: !page.onMessages
        height: visible ? implicitHeight : 0
        anchors.left: parent.left
        anchors.right: parent.right
        anchors.bottom: parent.bottom
    }
}
