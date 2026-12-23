import Quickshell
import QtQuick
import "shell/core"
import "shell/modules/connect"
import "shell/modules/connect/sms.js" as Sms
import "shell/designs/minimal"
import "shell/designs/minimal/connect/window"
import "fake.js" as Fake

// The Connect window off-screen with fake data (render.sh): one picture per
// state of the mockups: the device pages of CW1 (decision 175) and the
// Messages page's states of PS1 (170), each written as a PNG.
ShellRoot {
    id: root

    readonly property string out: Quickshell.env("GALLERY_OUT") || "."
    readonly property string style: Quickshell.env("GALLERY_STYLE") || "filled"
    readonly property var all: ["ConnectOverview", "ConnectAway", "ConnectFiles", "ConnectCommands", "ConnectNotifications", "ConnectSettings", "ConnectPair", "ConnectPairing", "ConnectAdd", "ConnectRequest", "ConnectSlim", "ConnectNone", "MessagesWindow", "MessagesNarrow", "MessagesNew", "MessagesFailed", "MessagesEmpty", "ConnectOverviewControls", "ConnectRequestControls", "MessagesWindowControls"]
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
            devices: Fake.devices()
        };
        Devices.adding = false;
        Devices.selected = Fake.device.id;
        Devices.page = "messages";
        Devices.pairing = "";
        Devices.error = "";
        Devices.now = Fake.now;
        Devices.plugins = Fake.plugins;
        Devices.notifications = Fake.notifications;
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

    // A page named ...Controls is the base page in a window without the
    // desktop's title bar (179 WC1): its own buttons.
    function setUp(which: string): size {
        const own = which.endsWith("Controls");
        const name = own ? which.slice(0, -8) : which;
        host.ownControls = own;
        host.frameless = own;
        reset();
        const big = Qt.size(1200, 760);
        const page = (id, p) => {
            Devices.selected = id;
            Devices.page = p;
            Devices.plugins = Fake.plugins;
            Devices.notifications = Fake.notifications;
        };
        switch (name) {
        case "ConnectOverview":
            page(Fake.device.id, "overview");
            return Qt.size(1100, 700);
        case "ConnectAway":
            page("fake_tv", "overview");
            {
                const ds = Fake.devices();
                ds[1] = Object.assign({}, ds[1], {
                    reachable: false,
                    battery: null,
                    can: {},
                    has: ds[1].can,
                    seen: Fake.now - 2 * 3600000,
                    last_battery: {
                        charge: 14,
                        charging: false
                    }
                });
                ConnectLink.state = {
                    available: true,
                    devices: ds
                };
            }
            page("fake_tab", "overview");
            return Qt.size(1100, 600);
        case "ConnectFiles":
            page(Fake.device.id, "files");
            return Qt.size(1100, 600);
        case "ConnectCommands":
            page("fake_work", "commands");
            return Qt.size(1100, 600);
        case "ConnectNotifications":
            page(Fake.device.id, "notifications");
            return Qt.size(1100, 600);
        case "ConnectSettings":
            page("fake_work", "settings");
            return Qt.size(1100, 900);
        case "ConnectPair":
            page("fake_new", "overview");
            return Qt.size(1100, 600);
        case "ConnectPairing":
            {
                const ds = Fake.devices();
                ds[4] = Object.assign({}, ds[4], {
                    pairing: "requested",
                    key: "4F2A91C7"
                });
                ConnectLink.state = {
                    available: true,
                    devices: ds
                };
            }
            page("fake_new", "overview");
            Devices.pairing = "fake_new";
            Devices.pairingSince = Fake.now - 6000;
            return Qt.size(1100, 600);
        case "ConnectAdd":
            Devices.addNew();
            return Qt.size(1100, 600);
        case "ConnectRequest":
            {
                const ds = Fake.devices();
                ds.push({
                    id: "fake_6a",
                    name: "Pixel 6a",
                    kind: "phone",
                    reachable: true,
                    paired: false,
                    pairing: "incoming",
                    key: "B03E77D1"
                });
                ConnectLink.state = {
                    available: true,
                    devices: ds
                };
            }
            page(Fake.device.id, "overview");
            return Qt.size(1100, 720);
        case "ConnectSlim":
            page("fake_tab", "overview");
            return Qt.size(760, 600);
        case "ConnectNone":
            ConnectLink.state = {
                available: true,
                devices: []
            };
            Messages.reset();
            return Qt.size(900, 500);
        case "MessagesWindow":
            Messages.selected = 1;
            Messages.unread = {
                "2": true
            };
            return big;
        case "MessagesNarrow":
            Messages.selected = 2;
            return Qt.size(760, 680);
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
        id: host
        property bool ownControls: false
        property bool frameless: false
        implicitWidth: 1300
        implicitHeight: 860
        color: Theme.surface

        Rectangle {
            id: win
            property size size: Qt.size(1000, 680)
            width: size.width
            height: size.height
            color: Look.surfaceColor("normal")
            ConnectView {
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
