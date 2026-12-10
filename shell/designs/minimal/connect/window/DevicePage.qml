import QtQuick
import Quickshell
import "../../../../core"
import "../../../../modules/connect"
import "../../../../modules/connect/devices.js" as D
import "../.."
import "../../blocks"
import ".."
import "pages"

// The device's page (CW1): the header, the tabs and the tab's page; a
// stranger or "Pair a new device…": the pairing page. Messages is the
// messages view (PS1) filling the page.
//   device (null with adding); messages: the messages view (keys)
Item {
    id: root

    property var device: Devices.device
    readonly property bool pairs: Devices.adding || (device !== null && !device.paired)
    readonly property alias messages: msgs
    readonly property bool onMessages: !pairs && Devices.shownPage === "messages"
    readonly property int pageTop: head.implicitHeight + (tabs.visible ? tabs.height + Look.space.md : 0)

    DeviceHeader {
        id: head
        visible: root.device !== null
        x: ConnectLook.threadPad
        width: parent.width - 2 * ConnectLook.threadPad
        device: root.device
        now: Devices.now
    }
    Label {
        id: addTitle
        visible: root.device === null && Devices.adding
        x: ConnectLook.threadPad
        y: Look.space.lg
        height: head.implicitHeight - Look.space.lg
        role: "title"
        verticalAlignment: Text.AlignVCenter
        text: "Pair a new device"
    }
    DeviceTabs {
        id: tabs
        visible: !root.pairs && root.device !== null
        x: ConnectLook.threadPad
        y: head.implicitHeight
    }

    MessagesView {
        id: msgs
        visible: root.onMessages
        focus: root.onMessages
        anchors.fill: parent
        anchors.topMargin: root.pageTop
    }
    StyledFlickable {
        visible: !root.onMessages && (root.device !== null || Devices.adding)
        anchors.fill: parent
        anchors.topMargin: root.pageTop
        contentHeight: page.height + 2 * Look.space.lg
        clip: true
        Loader {
            id: page
            x: ConnectLook.threadPad
            y: Look.space.sm
            width: Math.min(ConnectLook.pageMax, root.width - 2 * ConnectLook.threadPad)
            sourceComponent: root.pairs ? pair : ({
                    overview: overview,
                    files: files,
                    commands: commands,
                    notifications: notifications,
                    settings: settings
                })[Devices.shownPage] ?? overview
        }
    }
    Label {
        visible: root.device === null && !Devices.adding
        anchors.centerIn: parent
        role: "body"
        color: Theme.onSurfaceVariant
        text: Devices.available ? "Nothing paired yet: Pair a new device…" : "KDE Connect (kdeconnectd) is not running"
    }

    Component {
        id: overview
        OverviewPage {
            device: root.device
        }
    }
    Component {
        id: files
        FilesPage {
            device: root.device
        }
    }
    Component {
        id: commands
        CommandsPage {
            device: root.device
        }
    }
    Component {
        id: notifications
        NotificationsPage {
            device: root.device
        }
    }
    Component {
        id: settings
        SettingsPage {
            device: root.device
        }
    }
    Component {
        id: pair
        PairPage {
            device: Devices.adding ? null : root.device
        }
    }
}
