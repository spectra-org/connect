.pragma library

// Made-up conversations for the gallery (the mockup's PS1): no real names,
// numbers or texts. Times relative to `now` (Wednesday, 9 December 13:40).

const now = new Date(2026, 11, 9, 13, 40).getTime();
const min = 60000, day = 86400000;

function msg(thread, uid, ago, body, from, incoming, extra) {
    return Object.assign({
        thread: thread,
        uid: uid,
        date: now - ago,
        body: body,
        addresses: [from],
        kind: incoming ? "inbox" : "sent",
        read: true,
        sub_id: -1
    }, extra ?? {});
}

const mara = "+49 170 0000001", tom = "+49 171 0000002", ana = "+34 600 000003", jo = "+49 172 0000004", dent = "+49 151 00000000";

const contacts = [
    {
        name: "Mara Lindqvist",
        numbers: [mara]
    },
    {
        name: "Tom Becker",
        numbers: [tom]
    },
    {
        name: "Ana Ruiz",
        numbers: [ana]
    },
    {
        name: "Jonas Weber",
        numbers: [jo]
    }
];

const threads = {
    1: [msg(1, 1, day + 7 * 60 * min - 30 * min, "Did you get the tickets?", mara, true), msg(1, 2, day + 7 * 60 * min - 32 * min, "Yes, two for Friday 19:30", mara, false), msg(1, 3, 9 * min, "Great!", mara, true), msg(1, 4, 8 * min, "Are we still on for Friday? I can bring the board game if you want", mara, true, {
            read: false
        })],
    2: [msg(2, 1, 95 * min + 2 * min, "", tom, true, {
            attachments: [
                {
                    part: 1,
                    mime: "image/jpeg",
                    id: "PART_1.jpg"
                },
                {
                    part: 2,
                    mime: "image/jpeg",
                    id: "PART_2.jpg"
                }
            ]
        }), msg(2, 2, 95 * min, "Sent the photos, check the shared album", tom, true, {
            read: false
        })],
    3: [msg(3, 1, day + 22 * 60 * min, "See you on Tuesday at the station?", ana, true), msg(3, 2, day + 21 * 60 * min, "Thanks, see you then!", ana, false)],
    4: [msg(4, 1, 2 * day + 3 * 60 * min, "The parcel is at the neighbours'", jo, true)],
    5: [msg(5, 1, 7 * day, "Reminder: appointment on 12 Dec at 09:30", dent, true)]
};

function conversations() {
    const out = [];
    for (const t in threads) {
        const list = threads[t];
        out.push({
            thread: Number(t),
            newest: list[list.length - 1]
        });
    }
    out.sort((a, b) => b.newest.date - a.newest.date);
    return out;
}

const device = {
    id: "fake_pixel",
    name: "Pixel 8",
    kind: "phone",
    reachable: true,
    paired: true,
    main: true,
    pairing: "none",
    battery: {
        charge: 72,
        charging: false
    },
    can: {
        ping: true,
        ring: true,
        share: true,
        sms: true,
        commands: true,
        browse: true
    },
    unread: 2
};

// More devices for the Connect window's pages (CW1, decision 175).
const tablet = {
    id: "fake_tab",
    name: "Galaxy Tab",
    kind: "tablet",
    reachable: true,
    paired: true,
    pairing: "none",
    battery: {
        charge: 14,
        charging: false
    },
    can: {
        ping: true,
        ring: true,
        share: true,
        commands: true,
        browse: true,
        notifications: true
    },
    commands: [
        {
            key: "k1",
            name: "Silence tablet",
            command: "silence"
        }
    ],
    storage: {
        mounted: false,
        mount_point: "/run/user/1000/fake_tab",
        dirs: [
            {
                path: "/run/user/1000/fake_tab/primary",
                name: "Internal storage"
            }
        ]
    }
};

const laptop = {
    id: "fake_work",
    name: "Work laptop",
    kind: "laptop",
    reachable: true,
    paired: true,
    pairing: "none",
    key: "7C1D04AB",
    battery: {
        charge: 58,
        charging: true
    },
    can: {
        ping: true,
        ring: true,
        share: true,
        commands: true,
        notifications: true
    },
    commands: [
        {
            key: "l1",
            name: "Lock screen",
            command: "loginctl lock-session"
        },
        {
            key: "l2",
            name: "Suspend",
            command: "systemctl suspend"
        }
    ]
};

const tv = {
    id: "fake_tv",
    name: "Living room TV",
    kind: "tv",
    reachable: false,
    paired: true,
    pairing: "none",
    seen: now - day,
    has: {
        ping: true,
        share: true
    }
};

const stranger = {
    id: "fake_new",
    name: "Galaxy Tab S9",
    kind: "tablet",
    reachable: true,
    paired: false,
    pairing: "none"
};

// The phone with everything it offers when in reach (`has`) and its storage.
function phone(extra) {
    return Object.assign({}, device, {
        network: {
            kind: "5G",
            strength: 4
        },
        key: "4F2A91C7",
        commands: [
            {
                key: "p1",
                name: "Silence phone",
                command: "silence"
            },
            {
                key: "p2",
                name: "Start hotspot",
                command: "hotspot"
            }
        ],
        storage: {
            mounted: true,
            mount_point: "/run/user/1000/fake_pixel",
            dirs: [
                {
                    path: "/run/user/1000/fake_pixel/primary",
                    name: "Internal storage"
                },
                {
                    path: "/run/user/1000/fake_pixel/sdcard",
                    name: "SD card"
                }
            ]
        },
        can: Object.assign({}, device.can, {
            notifications: true
        })
    }, extra ?? {});
}

function devices() {
    return [phone(), tablet, laptop, tv, stranger];
}

// The plugins Settings lists for the laptop (made up).
const plugins = [["kdeconnect_battery", "Battery", true], ["kdeconnect_clipboard", "Clipboard", true], ["kdeconnect_notifications", "Notifications", true], ["kdeconnect_share", "Share", true], ["kdeconnect_ping", "Ping", true], ["kdeconnect_findmyphone", "Find my phone", true], ["kdeconnect_remotecommands", "Run commands", true], ["kdeconnect_mpriscontrol", "Media control", false], ["kdeconnect_mousepad", "Remote input", false]].map(p => ({
            id: p[0],
            name: p[1],
            enabled: p[2],
            loaded: p[2]
        }));

const notifications = [
    {
        id: "n1",
        app: "Chat",
        title: "Mara Lindqvist",
        text: "Are we still on for Friday? I can bring the board game if you want",
        replyable: true,
        dismissable: true
    },
    {
        id: "n2",
        app: "Calendar",
        title: "Dentist",
        text: "In 30 minutes · Hauptstraße 12",
        replyable: false,
        dismissable: true
    }
];
