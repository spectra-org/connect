pragma Singleton

import Quickshell
import QtQuick
import "devices.js" as D

// The window's devices and pages (CW1, shell decision 175): which device
// and page are shown, the pairing in progress, a device's plugins and the
// notifications it forwarded, and the actions. Fed by ConnectLink (role
// app); the gallery sets the properties itself. Data only.
//   devices, paired, strangers, requests: from the state
//   selected: the shown device's id; adding: the "Pair a new device…" page
//   device: the shown device; page: its tab (devices.js TABS)
//   pairing: the id we asked to pair (cleared once paired or given up)
//   plugins, notifications: the last answers for `device`
//   select(id), move(delta), tab(n), act(op, arg), pair(id), answer(id, yes),
//   setPlugin(id, on), unpair(), refresh(), loadPlugins(), loadNotifications()
Singleton {
    id: root

    readonly property var state: ConnectLink.state
    readonly property bool available: state?.available ?? false
    readonly property var devices: state?.devices ?? []
    readonly property var paired: D.paired(state)
    readonly property var strangers: D.strangers(state)
    readonly property var requests: D.requests(state)
    // The sidebar's order: paired, then the strangers.
    readonly property var listed: paired.concat(strangers)

    property string selected: ""
    property bool adding: false
    property string page: "overview"
    property string pairing: ""
    property real pairingSince: 0
    property var plugins: []
    property var notifications: []
    property string error: ""
    property real now: Date.now()
    property int seq: 0
    property int mountSeq: -1

    readonly property var device: adding ? null : (devices.find(d => d.id === selected) ?? fallback)
    readonly property var fallback: paired.find(d => d.reachable) ?? paired[0] ?? strangers[0] ?? null
    readonly property var tabs: D.tabs(device)
    // The page shown: the asked one when the device has it, else Overview.
    readonly property string shownPage: tabs.some(t => t[0] === page) ? page : "overview"
    // Seconds left of the pairing we asked for (kdeconnectd gives up at 30).
    readonly property int pairingLeft: pairing === "" ? 0 : Math.max(0, 30 - Math.floor((now - pairingSince) / 1000))

    function nextSeq(): int {
        seq += 1;
        return seq;
    }

    function send(obj: var): void {
        if (ConnectLink.live)
            ConnectLink.send(obj);
    }

    function select(id: string): void {
        adding = false;
        selected = id;
        error = "";
    }

    function addNew(): void {
        adding = true;
        error = "";
    }

    // j/k through the sidebar (paired, then strangers).
    function move(delta: int): void {
        const l = listed;
        if (l.length === 0)
            return;
        const at = adding ? l.length : l.findIndex(d => d.id === device?.id);
        const i = Math.max(0, Math.min(l.length - 1, at + delta));
        select(l[i].id);
    }

    // 1–6: the device's n-th tab.
    function tab(n: int): void {
        const t = tabs[n - 1];
        if (t)
            page = t[0];
    }

    // An action button: the service's, a page, or Files.
    function action(id: string): void {
        switch (id) {
        case "messages":
        case "commands":
            page = id;
            break;
        case "share":
            // The desktop's file chooser (the XDG portal); the service sends
            // what is picked.
            error = "";
            send({
                type: "send_pick",
                seq: nextSeq(),
                device: device?.id ?? ""
            });
            break;
        case "browse":
            mountSeq = nextSeq();
            send({
                type: "mount",
                seq: mountSeq,
                device: device?.id ?? ""
            });
            break;
        default:
            act(id, "");
        }
    }

    function act(op: string, arg: string): void {
        if (!device)
            return;
        const m = {
            type: op,
            seq: nextSeq(),
            device: device.id
        };
        if (op === "ping")
            m.message = "";
        else if (op === "share")
            m.url = arg;
        else if (op === "run")
            m.command = arg;
        send(m);
    }

    function pair(id: string): void {
        pairing = id;
        pairingSince = Date.now();
        now = pairingSince;
        send({
            type: "pair",
            seq: nextSeq(),
            device: id
        });
    }

    function cancelPairing(): void {
        if (pairing !== "")
            send({
                type: "reject",
                seq: nextSeq(),
                device: pairing
            });
        pairing = "";
    }

    function answer(id: string, yes: bool): void {
        send({
            type: yes ? "accept" : "reject",
            seq: nextSeq(),
            device: id
        });
        if (yes) {
            pairing = id;
            pairingSince = Date.now();
        }
    }

    function unpair(): void {
        if (device)
            send({
                type: "unpair",
                seq: nextSeq(),
                device: device.id
            });
    }

    // The shown device as the main device (`on`), or none; refused by the
    // service while `[connect] devices` sets the order.
    function setMain(on: bool): void {
        if (device)
            send({
                type: "set_main",
                seq: nextSeq(),
                device: on ? device.id : ""
            });
    }

    function refresh(): void {
        send({
            type: "refresh",
            seq: nextSeq()
        });
    }

    function setPlugin(id: string, on: bool): void {
        if (!device)
            return;
        // Shown at once; the answer to the next `plugins` confirms it.
        plugins = plugins.map(p => p.id === id ? Object.assign({}, p, {
                enabled: on
            }) : p);
        send({
            type: "set_plugin",
            seq: nextSeq(),
            device: device.id,
            plugin: id,
            enabled: on
        });
        Qt.callLater(loadPlugins);
    }

    function loadPlugins(): void {
        if (device?.paired)
            send({
                type: "plugins",
                seq: nextSeq(),
                device: device.id
            });
    }

    function loadNotifications(): void {
        if (device?.reachable && device.can?.notifications)
            send({
                type: "notifications",
                seq: nextSeq(),
                device: device.id
            });
        else
            notifications = [];
    }

    function take(m: var): void {
        switch (m.type) {
        case "show":
            select(m.device);
            if (m.page)
                page = m.page;
            break;
        case "plugins":
            if (m.device === device?.id)
                plugins = m.plugins;
            break;
        case "notifications":
            if (m.device === device?.id)
                notifications = m.notifications;
            break;
        case "notified":
            if (m.device === device?.id && shownPage === "notifications")
                loadNotifications();
            break;
        case "done":
            if (m.error)
                error = m.error;
            else if (m.seq === mountSeq)
                // Mounted: Files lists it under Places.
                Quickshell.execDetached(["spectra-files", "app", "open"]);
            if (m.seq === mountSeq)
                mountSeq = -1;
            break;
        }
    }

    // Our request answered: the device opens on Overview; refused or
    // timed out: the pairing ends.
    function pairingAnswered(): void {
        if (pairing === "")
            return;
        const d = devices.find(x => x.id === pairing);
        if (d?.paired) {
            select(d.id);
            page = "overview";
            pairing = "";
        } else if (!d || (d.pairing === "none" && Date.now() - pairingSince > 2000)) {
            pairing = "";
        }
    }
    onDeviceChanged: {
        plugins = [];
        notifications = [];
        if (shownPage === "settings")
            loadPlugins();
        if (shownPage === "notifications")
            loadNotifications();
    }
    onShownPageChanged: {
        if (shownPage === "settings")
            loadPlugins();
        if (shownPage === "notifications")
            loadNotifications();
    }

    Connections {
        target: ConnectLink
        function onMessage(msg) {
            root.take(msg);
        }
        function onStateChanged() {
            root.pairingAnswered();
        }
    }

    Timer {
        interval: root.pairing !== "" ? 1000 : 30000
        repeat: true
        running: true
        onTriggered: root.now = Date.now()
    }
}
