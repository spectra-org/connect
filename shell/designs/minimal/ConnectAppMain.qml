import Quickshell
import QtQuick
import "../../modules/connect"
import "connect/window"

// The connect app process's design root: the messages window. First makes
// sure it is the only app (ConnectApp.link.claim(): an older one is raised
// and this one quits). Closing hides the window and keeps its state, so
// reopening is instant.
Scope {
    id: root

    property bool mine: false
    readonly property bool open: ConnectApp.openOn !== ""
    property bool made: false
    property string lastOn: ""

    Connections {
        target: ConnectApp.link
        function onClaimed() {
            root.mine = true;
        }
    }

    LazyLoader {
        active: root.mine && root.made
        MessagesWindow {
            open: root.open
            screen: Quickshell.screens.find(s => s.name === root.lastOn) ?? Quickshell.screens[0]
        }
    }

    onOpenChanged: {
        if (open) {
            lastOn = ConnectApp.openOn;
            made = true;
        }
    }
    Component.onCompleted: {
        made = open;
        lastOn = ConnectApp.openOn;
        ConnectApp.link.claim();
    }
}
