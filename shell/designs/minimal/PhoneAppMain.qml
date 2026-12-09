import Quickshell
import QtQuick
import "../../modules/phone"
import "phone/window"

// The phone app process's design root: the messages window. First makes
// sure it is the only app (PhoneApp.link.claim(): an older one is raised
// and this one quits). Closing hides the window and keeps its state, so
// reopening is instant.
Scope {
    id: root

    property bool mine: false
    readonly property bool open: PhoneApp.openOn !== ""
    property bool made: false
    property string lastOn: ""

    Connections {
        target: PhoneApp.link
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
            lastOn = PhoneApp.openOn;
            made = true;
        }
    }
    Component.onCompleted: {
        made = open;
        lastOn = PhoneApp.openOn;
        PhoneApp.link.claim();
    }
}
