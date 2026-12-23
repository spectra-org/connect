import Quickshell
import QtQuick
import "../../../../core"
import "../../../../modules/connect"
import "../.."
import ".."

// The Connect window (CW1, decision 175): AppWindow titled "Connect" (class
// spectra-connect, the app's own app id), ConnectView inside. Esc that
// nothing in it took closes it.
//   screen: the screen it opens on (sizes it)
AppWindow {
    id: win

    title: "Connect"
    mode: ConnectApp.windowMode
    decorations: ConnectApp.decorations
    memory: Paths.stateDir + "/connect/window.json"
    preferred: Qt.size(Math.round(Math.min(ConnectLook.floatSize.width, (screen?.width ?? ConnectLook.floatSize.width) * ConnectLook.floatShare)), Math.round(Math.min(ConnectLook.floatSize.height, (screen?.height ?? ConnectLook.floatSize.height) * ConnectLook.floatShare)))
    minimum: ConnectLook.windowMin
    onCloseRequested: ConnectApp.close()

    Binding {
        target: Messages
        property: "looking"
        value: win.visible && (win.hypr?.focused ?? false) && Devices.shownPage === "messages" && !Devices.adding
    }

    Connections {
        target: ConnectApp
        function onWindowRaise() {
            win.hypr.raise();
        }
        function onWindowToggle() {
            if (win.hypr.focused)
                ConnectApp.close();
            else
                win.hypr.raise();
        }
    }

    ConnectView {
        anchors.fill: parent
        focus: true
    }
}
