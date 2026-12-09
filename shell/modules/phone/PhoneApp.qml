pragma Singleton
pragma ComponentBehavior: Bound

import Quickshell.Io
import QtQuick
import "../windows"

// The messages window: its own Quickshell process like files and music
// (`qs -p shell/phone-app.qml`, AppLink); AppWindowState does
// open/close/toggle. In the shell: the global spectra:messages and
// `qs ipc call messages toggle|open|close`. In the app: IPC target
// `phoneapp` (also `quit`). Closing hides it (the process stays, reopening
// is instant).
AppWindowState {
    id: root

    name: "phone"
    shortcut: "messages"
    description: "Toggle the phone's messages window"

    IpcHandler {
        target: root.ipcTarget

        function toggle(): void {
            root.toggle();
        }
        function open(): void {
            root.open();
        }
        function close(): void {
            root.close();
        }
        function quit(): void {
            root.quit();
        }
    }
}
