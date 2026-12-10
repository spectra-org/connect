import Quickshell
import QtQuick
import "../../../../core"
import "../../../../modules/connect"
import "../.."
import ".."

// The messages window: AppWindow titled "Spectra Messages" (class
// spectra-connect, the app's own app id), PS1 inside. Esc that nothing in it
// took closes it.
//   screen: the screen it opens on (sizes it)
AppWindow {
    id: win

    title: "Spectra Messages"
    mode: ConnectApp.windowMode
    memory: Paths.stateDir + "/connect/window.json"
    preferred: Qt.size(Math.round(Math.min(ConnectLook.floatSize.width, (screen?.width ?? ConnectLook.floatSize.width) * ConnectLook.floatShare)), Math.round(Math.min(ConnectLook.floatSize.height, (screen?.height ?? ConnectLook.floatSize.height) * ConnectLook.floatShare)))
    minimum: ConnectLook.windowMin
    onCloseRequested: ConnectApp.close()

    Binding {
        target: Messages
        property: "looking"
        value: win.visible && (win.hypr?.focused ?? false)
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

    MessagesView {
        anchors.fill: parent
        focus: true
    }
}
