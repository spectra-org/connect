import Quickshell
import QtQuick
import "../../../../core"
import "../../../../modules/phone"
import "../.."
import ".."

// The messages window: AppWindow titled "Spectra Messages" (class
// spectra-phone, the app's own app id), PS1 inside. Esc that nothing in it
// took closes it.
//   screen: the screen it opens on (sizes it)
AppWindow {
    id: win

    title: "Spectra Messages"
    mode: PhoneApp.windowMode
    memory: Paths.stateDir + "/phone/window.json"
    preferred: Qt.size(Math.round(Math.min(PhoneLook.floatSize.width, (screen?.width ?? PhoneLook.floatSize.width) * PhoneLook.floatShare)), Math.round(Math.min(PhoneLook.floatSize.height, (screen?.height ?? PhoneLook.floatSize.height) * PhoneLook.floatShare)))
    minimum: PhoneLook.windowMin
    onCloseRequested: PhoneApp.close()

    Binding {
        target: Messages
        property: "looking"
        value: win.visible && (win.hypr?.focused ?? false)
    }

    Connections {
        target: PhoneApp
        function onWindowRaise() {
            win.hypr.raise();
        }
        function onWindowToggle() {
            if (win.hypr.focused)
                PhoneApp.close();
            else
                win.hypr.raise();
        }
    }

    MessagesView {
        anchors.fill: parent
        focus: true
    }
}
