pragma Singleton

import Quickshell
import QtQuick
import "../../core"

// The window's connection to `spectra-connect` (ServiceLink, role `app`;
// docs/protocol.md). Starts the service when none answers. Data only;
// messages and numbers are never logged.
//   state: the last `state`; connected
//   message(msg): every other message (Messages takes them)
//   send(obj)
Singleton {
    id: root

    readonly property bool connected: link.connected && link.versionOk
    // false: no service (the gallery fills Messages itself).
    property bool live: true
    property var state: ({
            available: false,
            devices: []
        })

    signal message(var msg)

    function send(obj: var): void {
        if (connected)
            link.send(obj);
    }

    ServiceLink {
        id: link
        app: "connect"
        binEnv: "SPECTRA_CONNECT"
        client: "window"
        onHello: ok => {
            if (ok)
                link.send({
                    type: "hello",
                    client: "window",
                    role: "app"
                });
        }
        onLost: {
            if (root.live)
                root.state = {
                    available: false,
                    devices: []
                };
        }
        onRetried: {
            if (root.live)
                link.start();
        }
        onMessage: msg => {
            if (!root.live)
                return;
            if (msg.type === "state")
                root.state = msg.state;
            else
                root.message(msg);
        }
    }
}
