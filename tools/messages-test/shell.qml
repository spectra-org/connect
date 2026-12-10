import Quickshell
import QtQuick
import "shell/modules/connect"
import "shell/modules/connect/sms.js" as Sms

// The messages window's model tests (run.sh). Prints "MESSAGES OK <n>" or
// "MESSAGES FAIL ..." lines, then quits. Made-up numbers and texts only.
ShellRoot {
    Component.onCompleted: {
        let n = 0, fails = 0;
        function eq(name, got, want) {
            n++;
            const g = JSON.stringify(got), w = JSON.stringify(want);
            if (g !== w) {
                fails++;
                console.log("MESSAGES FAIL " + name + ": got " + g + " want " + w);
            }
        }
        const m = (thread, uid, date, body, kind, extra) => Object.assign({
                thread: thread,
                uid: uid,
                date: date,
                body: body,
                addresses: ["+49 170 1234567"],
                kind: kind ?? "inbox",
                read: true,
                sub_id: -1
            }, extra ?? {});

        // sms.js
        eq("key", Sms.key("+49 170 1234567"), Sms.key("0170 1234567"));
        const names = Sms.names([
            {
                name: "Mara",
                numbers: ["0170 1234567"]
            }
        ]);
        eq("title by contact", Sms.title(["+49 170 1234567"], names), "Mara");
        eq("title by number", Sms.title(["+1 555 0100"], names), "+1 555 0100");
        eq("initials", [Sms.initials("Mara Lindqvist"), Sms.initials("Tom"), Sms.initials("+49 1")], ["ML", "T", "#"]);
        let list = Sms.mergeNewest([], m(1, 1, 100, "a"));
        list = Sms.mergeNewest(list, m(2, 1, 300, "b"));
        list = Sms.mergeNewest(list, m(1, 2, 200, "c"));
        list = Sms.mergeNewest(list, m(1, 0, 50, "older"));
        eq("newest per thread, newest first", list.map(c => c.newest.body), ["b", "c"]);
        let th = Sms.mergeThread([], m(1, 2, 200, "c"));
        th = Sms.mergeThread(th, m(1, 1, 100, "a"));
        th = Sms.mergeThread(th, m(1, 2, 200, "c, read"));
        eq("thread oldest first, by uid", th.map(x => x.body), ["a", "c, read"]);
        const now = new Date(2026, 11, 9, 13, 40).getTime();
        const rows = Sms.rows([m(1, 1, now - 86400000, "y"), m(1, 2, now - 60000, "t1", "sent"), m(1, 3, now - 30000, "t2", "sent")], now);
        eq("rows", rows.map(r => r.kind === "day" ? r.text : r.m.body + (r.last ? "." : "")), ["Yesterday", "y.", "Today", "t1", "t2."]);
        eq("ago", [Sms.ago(0, now), Sms.ago(now - 5000, now), Sms.ago(now - 120000, now)], ["not synced yet", "synced just now", "synced 2 min ago"]);
        eq("when today", Sms.when(now - 3600000, now), Sms.clock(now - 3600000));
        eq("when yesterday", Sms.when(now - 86400000, now), "Yesterday");

        // Messages, fed as the service feeds it.
        ConnectLink.live = false;
        ConnectLink.state = {
            available: true,
            devices: [
                {
                    id: "p1",
                    name: "Phone",
                    paired: true,
                    reachable: true,
                    can: {
                        sms: true
                    }
                }
            ]
        };
        eq("device", Messages.device, "p1");
        Messages.take({
            type: "conversations",
            seq: 1,
            device: "p1",
            conversations: [m(1, 1, 100, "one"), m(2, 1, 200, "two", "inbox", {
                    read: false
                })],
            unread: [2],
            synced: 5
        });
        eq("list", Messages.list.map(c => [c.thread, c.unread]), [[2, true], [1, false]]);
        eq("synced", Messages.synced, 5);
        Messages.take({
            type: "conversations",
            seq: 2,
            device: "other",
            conversations: [m(9, 1, 900, "not ours")]
        });
        eq("another device's are left out", Messages.list.length, 2);
        Messages.open(2);
        eq("opened and seen", [Messages.selected, Messages.list[0].unread], [2, false]);
        Messages.take({
            type: "sms",
            device: "p1",
            message: m(1, 2, 300, "new", "inbox", {
                read: false
            })
        });
        eq("a new one comes first, unread", Messages.list.map(c => [c.thread, c.unread]), [[1, true], [2, false]]);
        eq("its thread", (Messages.threads[1] ?? []).map(x => x.body), ["one", "new"]);
        Messages.looking = true;
        Messages.take({
            type: "sms",
            device: "p1",
            message: m(2, 2, 400, "while looking", "inbox", {
                read: false
            })
        });
        eq("seen in the open thread", Messages.list[0].unread, false);
        eq("send", Messages.send("  hi  "), true);
        eq("pending", Messages.threadPending.map(p => p.text), ["hi"]);
        Messages.failed(Messages.pending[0].seq, "not in reach");
        eq("failed", Messages.pending[0].error, "not in reach");
        Messages.take({
            type: "sms",
            device: "p1",
            message: m(2, 3, 500, "hi", "sent")
        });
        eq("on the phone: not pending", Messages.pending.length, 0);
        Messages.startNew();
        Messages.to = "0160 7654321";
        Messages.send("first");
        Messages.take({
            type: "sms",
            device: "p1",
            message: m(7, 1, 600, "first", "sent", {
                addresses: ["+49 160 7654321"]
            })
        });
        eq("a new conversation opens", [Messages.composing, Messages.selected, Messages.pending.length], [false, 7, 0]);
        Messages.search = "new";
        eq("search", Messages.list.map(c => c.thread), [1]);
        Messages.search = "";
        // Devices: the window's devices and pages (CW1, 175).
        const dev = (id, extra) => Object.assign({
                id: id,
                name: id.toUpperCase(),
                kind: "phone",
                reachable: true,
                paired: true,
                pairing: "none",
                can: {
                    sms: true
                }
            }, extra ?? {});
        ConnectLink.state = {
            available: true,
            devices: [dev("p1"), dev("t1", {
                    kind: "tablet",
                    can: {}
                }), dev("a1", {
                    reachable: false,
                    can: {},
                    has: {
                        sms: true
                    }
                }), dev("s1", {
                    paired: false
                })]
        };
        Devices.selected = "";
        eq("first paired in reach", Devices.device.id, "p1");
        eq("sidebar order", Devices.listed.map(d => d.id), ["p1", "t1", "a1", "s1"]);
        Devices.move(1);
        eq("j", Devices.device.id, "t1");
        eq("no Messages without SMS", Devices.tabs.map(t => t[0]), ["overview", "files", "commands", "notifications", "settings"]);
        eq("Messages has no device", Messages.device, "");
        Devices.tab(5);
        eq("5: Settings", Devices.shownPage, "settings");
        Devices.move(1);
        eq("away: Messages from has", Devices.tabs.length, 6);
        Devices.take({
            type: "show",
            device: "p1",
            page: "messages"
        });
        eq("show with a page", [Devices.device.id, Devices.shownPage, Messages.device], ["p1", "messages", "p1"]);
        Devices.move(9);
        eq("k/j stop at the end", Devices.device.id, "s1");
        eq("a stranger has no tabs", Devices.tabs.length, 0);
        Devices.pair("s1");
        eq("pairing", [Devices.pairing, Devices.pairingLeft], ["s1", 30]);
        const st = JSON.parse(JSON.stringify(ConnectLink.state));
        st.devices[3].paired = true;
        ConnectLink.state = st;
        eq("paired: opens on Overview", [Devices.pairing, Devices.device.id, Devices.shownPage], ["", "s1", "overview"]);
        Devices.addNew();
        eq("Pair a new device", [Devices.adding, Devices.device], [true, null]);

        console.log(fails === 0 ? "MESSAGES OK " + n : "MESSAGES " + fails + " of " + n + " failed");
        Qt.quit();
    }
}
