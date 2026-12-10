pragma Singleton

import Quickshell
import QtQuick
import "sms.js" as Sms

// The messages window's data: one device's conversations, the open thread,
// names from the phone's contacts, unread ones and messages being sent.
// Fed by ConnectLink (role app); the gallery sets the properties itself
// (ConnectLink.live false). Data only.
//   device, deviceInfo: the device shown (`show`, else the one paired phone
//     with SMS in reach, else the first paired one)
//   list: the conversations shown ({thread, newest, title, unread}, newest
//     first, filtered by `search`); cursor: the selected index in it
//   selected: the open conversation's thread (-1: none); composing: a new
//     message (to `to`); thread: its rows (Sms.rows), pending: messages
//     sent from here and not on the phone yet
//   open(thread), move(delta), send(text), older(), startNew(), refresh()
Singleton {
    id: root

    property string shown: ""
    readonly property var devices: ConnectLink.state?.devices ?? []
    readonly property var deviceInfo: {
        const ds = devices;
        const named = ds.find(d => d.id === shown);
        if (named)
            return named;
        const sms = ds.filter(d => d.paired && d.can?.sms);
        return sms.find(d => d.reachable) ?? sms[0] ?? ds.find(d => d.paired) ?? null;
    }
    readonly property string device: deviceInfo?.id ?? ""
    readonly property bool available: ConnectLink.state?.available ?? false

    property var conversations: []
    property var unread: ({})
    property var byKey: ({})
    property var threads: ({})
    property real synced: 0
    property var pending: []
    property string search: ""
    property int selected: -1
    property bool composing: false
    property string to: ""
    // The window has the focus: a message coming into the open thread is seen.
    property bool looking: false
    property real now: Date.now()
    property int seq: 0

    readonly property var list: {
        const out = [];
        for (const c of conversations) {
            const t = Sms.title(c.newest.addresses, byKey);
            if (Sms.matches(c, t, search))
                out.push({
                    thread: c.thread,
                    newest: c.newest,
                    title: t,
                    unread: unread[c.thread] === true
                });
        }
        return out;
    }
    readonly property int cursor: list.findIndex(c => c.thread === selected)
    readonly property var current: list.find(c => c.thread === selected) ?? conversations.find(c => c.thread === selected) ?? null
    readonly property string currentTitle: composing ? "New message" : current ? Sms.title(current.newest.addresses, byKey) : ""
    readonly property var thread: Sms.rows(threads[selected] ?? [], now)
    readonly property var threadPending: pending.filter(p => composing ? p.thread === -1 : p.thread === selected)

    function nextSeq(): int {
        seq += 1;
        return seq;
    }

    function reset(): void {
        conversations = [];
        unread = {};
        byKey = {};
        threads = {};
        synced = 0;
        pending = [];
        selected = -1;
        composing = false;
    }

    function refresh(): void {
        if (!ConnectLink.live || !ConnectLink.connected || device === "")
            return;
        ConnectLink.send({
            type: "conversations",
            seq: nextSeq(),
            device: device
        });
        ConnectLink.send({
            type: "contacts",
            seq: nextSeq(),
            device: device
        });
    }

    function open(thread: int): void {
        composing = false;
        selected = thread;
        if (thread < 0)
            return;
        seen(thread);
        if (ConnectLink.live)
            ConnectLink.send({
                type: "messages",
                seq: nextSeq(),
                device: device,
                thread: thread
            });
    }

    function seen(thread: int): void {
        if (unread[thread] !== true)
            return;
        const u = Object.assign({}, unread);
        delete u[thread];
        unread = u;
        ConnectLink.send({
            type: "seen",
            seq: nextSeq(),
            device: device,
            thread: thread
        });
    }

    // The next (+1) or previous (-1) conversation in the list.
    function move(delta: int): void {
        if (list.length === 0)
            return;
        const i = cursor < 0 ? (delta > 0 ? 0 : list.length - 1) : Math.max(0, Math.min(list.length - 1, cursor + delta));
        open(list[i].thread);
    }

    function older(): void {
        const have = (threads[selected] ?? []).length;
        if (selected >= 0 && ConnectLink.live)
            ConnectLink.send({
                type: "messages",
                seq: nextSeq(),
                device: device,
                thread: selected,
                skip: have
            });
    }

    function startNew(): void {
        selected = -1;
        to = "";
        composing = true;
    }

    // Sends to the open conversation, or to `to` (numbers, comma separated).
    function send(text: string): bool {
        const t = text.trim();
        if (t === "" || (!composing && selected < 0))
            return false;
        const numbers = to.split(",").map(s => s.trim()).filter(s => s !== "");
        if (composing && numbers.length === 0)
            return false;
        const s = nextSeq();
        const msg = {
            type: "send_sms",
            seq: s,
            device: device,
            text: t
        };
        if (composing)
            msg.to = numbers;
        else
            msg.thread = selected;
        pending = pending.concat([
            {
                seq: s,
                thread: composing ? -1 : selected,
                to: numbers,
                text: t,
                date: Date.now(),
                error: ""
            }
        ]);
        ConnectLink.send(msg);
        return true;
    }

    // A message not sent: once more.
    function retry(seq: int): void {
        const p = pending.find(x => x.seq === seq);
        if (!p)
            return;
        pending = pending.filter(x => x.seq !== seq);
        if (p.thread >= 0) {
            const keep = selected;
            selected = p.thread;
            send(p.text);
            selected = keep;
        }
    }

    function take(m: var): void {
        if (m.device !== undefined && m.device !== device && m.type !== "show")
            return;
        switch (m.type) {
        case "show":
            shown = m.device;
            break;
        case "conversations":
            {
                let list = [];
                const th = Object.assign({}, threads);
                for (const c of m.conversations) {
                    list = Sms.mergeNewest(list, c);
                    th[c.thread] = Sms.mergeThread(th[c.thread] ?? [], c);
                }
                for (const c of conversations)
                    list = Sms.mergeNewest(list, c.newest);
                conversations = list;
                threads = th;
                const u = {};
                for (const t of m.unread ?? [])
                    u[t] = true;
                unread = u;
                if (m.synced > synced)
                    synced = m.synced;
            }
            break;
        case "messages":
            {
                const th = Object.assign({}, threads);
                for (const x of m.messages)
                    th[m.thread] = Sms.mergeThread(th[m.thread] ?? [], x);
                threads = th;
            }
            break;
        case "sms":
            arrived(m.message);
            break;
        case "contacts":
            byKey = Sms.names(m.contacts);
            break;
        }
    }

    function arrived(x: var): void {
        conversations = Sms.mergeNewest(conversations, x);
        const th = Object.assign({}, threads);
        th[x.thread] = Sms.mergeThread(th[x.thread] ?? [], x);
        threads = th;
        synced = Date.now();
        if (Sms.incoming(x) && !x.read) {
            const newest = conversations.find(c => c.thread === x.thread)?.newest;
            if (newest?.uid === x.uid) {
                const u = Object.assign({}, unread);
                u[x.thread] = true;
                unread = u;
                if (looking && x.thread === selected)
                    seen(x.thread);
            }
        } else if (!Sms.incoming(x)) {
            // Ours arrived on the phone: no longer pending. A new
            // conversation opens where it went.
            const p = pending.find(p => p.text === x.body && (p.thread === x.thread || (p.thread === -1 && p.to.some(n => (x.addresses ?? []).some(a => Sms.key(a) === Sms.key(n))))));
            if (p) {
                pending = pending.filter(q => q !== p);
                if (p.thread === -1 && composing) {
                    composing = false;
                    open(x.thread);
                }
            }
        }
    }

    function failed(seq: int, error: string): void {
        const i = pending.findIndex(p => p.seq === seq);
        if (i < 0 || error === "")
            return;
        const ps = pending.slice();
        ps[i] = Object.assign({}, ps[i], {
            error: error
        });
        pending = ps;
    }

    onLookingChanged: {
        if (looking && selected >= 0)
            seen(selected);
    }
    onDeviceChanged: {
        reset();
        refresh();
    }

    Connections {
        target: ConnectLink
        function onConnectedChanged() {
            if (ConnectLink.connected)
                root.refresh();
        }
        function onMessage(msg) {
            if (msg.type === "done")
                root.failed(msg.seq, msg.error ?? "");
            else
                root.take(msg);
        }
    }

    Timer {
        interval: 30000
        repeat: true
        running: true
        onTriggered: root.now = Date.now()
    }
}
