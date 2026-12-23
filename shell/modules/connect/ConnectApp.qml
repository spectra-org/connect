pragma Singleton
pragma ComponentBehavior: Bound

import Quickshell.Io
import QtQuick
import "../windows"

// The Connect window: its own Quickshell process like files and music
// (`qs -p shell/connect-app.qml`, AppLink); AppWindowState does
// open/close/toggle. In the shell: the global spectra:messages and
// `qs ipc call messages toggle|open|close`. In the app: IPC target
// `connectapp` (also `quit`). Closing hides it (the process stays, reopening
// is instant).
AppWindowState {
    id: root

    name: "connect"
    shortcut: "messages"
    description: "Toggle the Connect window"
    // The service's state carries `decorations` (the config's).
    conf: ConnectLink.state ?? ({})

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
