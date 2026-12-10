import Quickshell
import QtQuick
import "shell/core"
import "shell/modules/connect"
import "shell/modules/connect/sms.js" as Sms
import "shell/designs/minimal"
import "shell/designs/minimal/connect/window"
import "fake.js" as Fake

// The messages window off-screen with fake data (render.sh): one page per
// state of the mockup's PS1 (decision 170), each written as a PNG.
ShellRoot {
    id: root

    readonly property string out: Quickshell.env("GALLERY_OUT") || "."
    readonly property string style: Quickshell.env("GALLERY_STYLE") || "filled"
    readonly property var all: ["MessagesWindow", "MessagesNarrow", "MessagesNew", "MessagesFailed", "MessagesEmpty"]
    readonly property var pages: {
        const want = (Quickshell.env("GALLERY_PAGES") || "").split(",").filter(p => p !== "");
        return want.length === 0 ? all : want;
    }
    property int index: -1

    // Everything from the fake phone, as the service would have sent it.
    function reset(): void {
        ConnectLink.live = false;
        ConnectLink.state = {
            available: true,
            devices: [Fake.device]
        };
        Messages.reset();
        Messages.now = Fake.now;
        Messages.synced = Fake.now - 2 * 60000;
        Messages.search = "";
        Messages.byKey = Sms.names(Fake.contacts);
        Messages.conversations = Fake.conversations();
        Messages.threads = Fake.threads;
        Messages.unread = {
            "1": true,
            "2": true
        };
    }

    function setUp(name: string): size {
        reset();
        const big = Qt.size(1000, 680);
        switch (name) {
        case "MessagesWindow":
            Messages.selected = 1;
            Messages.unread = {
                "2": true
            };
            return big;
        case "MessagesNarrow":
            Messages.selected = 2;
            return Qt.size(420, 680);
        case "MessagesNew":
            Messages.startNew();
            Messages.to = "+49 160 0000009";
            Messages.pending = [
                {
                    seq: 1,
                    thread: -1,
                    to: ["+49 160 0000009"],
                    text: "Hi, it's me, new number",
                    date: Fake.now,
                    error: ""
                }
            ];
            return big;
        case "MessagesFailed":
            Messages.selected = 3;
            Messages.pending = [
                {
                    seq: 2,
                    thread: 3,
                    to: [],
                    text: "On my way",
                    date: Fake.now,
                    error: "Pixel 8 is not in reach"
                }
            ];
            return big;
        case "MessagesEmpty":
            ConnectLink.state = {
                available: false,
                devices: []
            };
            Messages.reset();
            return big;
        }
        return big;
    }

    function next(): void {
        index++;
        if (index >= pages.length) {
            console.log("GALLERY DONE");
            Qt.quit();
            return;
        }
        win.size = setUp(pages[index]);
        grab.restart();
    }

    Component.onCompleted: {
        ConnectLink.live = false;
        ThemeFile.fake = {
            style: root.style,
            font: "rubik"
        };
        Qt.callLater(root.next);
    }

    FloatingWindow {
        implicitWidth: 1200
        implicitHeight: 800
        color: Theme.surface

        Rectangle {
            id: win
            property size size: Qt.size(1000, 680)
            width: size.width
            height: size.height
            color: Look.surfaceColor("normal")
            MessagesView {
                anchors.fill: parent
            }
        }
        Timer {
            id: grab
            interval: 900
            onTriggered: {
                const path = root.out + "/" + root.pages[root.index] + "-" + root.style + ".png";
                win.grabToImage(r => {
                    r.saveToFile(path);
                    console.log("GALLERY WROTE " + path);
                    root.next();
                });
            }
        }
    }
}
