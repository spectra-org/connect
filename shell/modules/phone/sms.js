.pragma library

// The messages window's pure parts: merging what the service sends, names
// for numbers, and the labels (times, days). No QML, so a probe can run it.

// What a number is matched by: its last nine digits (the service's
// number_key), so "+49 170 1234567" and "0170 1234567" are one.
function key(number) {
    const d = String(number ?? "").replace(/[^0-9]/g, "");
    return d.slice(-9);
}

// {key: name} from the service's contacts.
function names(contacts) {
    const out = {};
    for (const c of contacts ?? [])
        for (const n of c.numbers ?? []) {
            const k = key(n);
            if (k !== "" && out[k] === undefined)
                out[k] = c.name;
        }
    return out;
}

// A conversation's title: the names of its numbers, else the numbers.
function title(addresses, byKey) {
    const a = addresses ?? [];
    if (a.length === 0)
        return "Unknown";
    return a.map(n => byKey[key(n)] ?? n).join(", ");
}

// Two letters of a name, "#" for a bare number.
function initials(name) {
    const s = String(name ?? "").trim();
    if (s === "" || /^[+0-9 ()-]+$/.test(s))
        return "#";
    const w = s.split(/[\s,]+/).filter(x => x !== "");
    return ((w[0]?.[0] ?? "") + (w.length > 1 ? w[w.length - 1][0] : "")).toUpperCase();
}

// A stable colour index for a name (0 .. n-1).
function hue(name, n) {
    let h = 0;
    for (const ch of String(name ?? ""))
        h = (h * 31 + ch.charCodeAt(0)) >>> 0;
    return h % n;
}

function incoming(m) {
    return m?.kind === "inbox";
}

// The conversation list with `m` in it: one entry per thread (its newest
// message), newest first. `list`: [{thread, newest}].
function mergeNewest(list, m) {
    const out = list.slice();
    const i = out.findIndex(c => c.thread === m.thread);
    if (i >= 0) {
        const old = out[i].newest;
        if (old.date > m.date || (old.date === m.date && old.uid > m.uid))
            return list;
        out.splice(i, 1);
    }
    out.push({
        thread: m.thread,
        newest: m
    });
    out.sort((a, b) => b.newest.date - a.newest.date);
    return out;
}

// A thread's messages with `m` in it (same uid replaced), oldest first.
function mergeThread(list, m) {
    const out = list.filter(x => x.uid !== m.uid);
    out.push(m);
    out.sort((a, b) => a.date - b.date || a.uid - b.uid);
    return out;
}

// "Today", "Yesterday", a weekday within the week, else "2 Dec" ("2 Dec
// 2025" in another year).
function day(ms, now) {
    const d = new Date(ms), n = new Date(now);
    const start = x => new Date(x.getFullYear(), x.getMonth(), x.getDate()).getTime();
    const days = Math.round((start(n) - start(d)) / 86400000);
    if (days === 0)
        return "Today";
    if (days === 1)
        return "Yesterday";
    if (days > 1 && days < 7)
        return d.toLocaleDateString(Qt.locale(), "dddd");
    return d.toLocaleDateString(Qt.locale(), d.getFullYear() === n.getFullYear() ? "d MMM" : "d MMM yyyy");
}

function clock(ms) {
    return new Date(ms).toLocaleTimeString(Qt.locale(), "HH:mm");
}

// The list's time: the clock today, "Yesterday", a short weekday within the
// week, else the day.
function when(ms, now) {
    const l = day(ms, now);
    if (l === "Today")
        return clock(ms);
    if (l !== "Yesterday" && now - ms < 7 * 86400000 && l.indexOf(" ") < 0)
        return new Date(ms).toLocaleDateString(Qt.locale(), "ddd");
    return l;
}

// The thread's rows: a day separator before each day's first message.
//   [{kind: "day", text}, {kind: "msg", m, last}] (last: the last of a run
//   from one side, which shows its time)
function rows(messages, now) {
    const out = [];
    let lastDay = "";
    for (let i = 0; i < messages.length; i++) {
        const m = messages[i];
        const d = day(m.date, now);
        if (d !== lastDay) {
            out.push({
                kind: "day",
                text: d
            });
            lastDay = d;
        }
        const next = messages[i + 1];
        const last = !next || incoming(next) !== incoming(m) || day(next.date, now) !== d || next.date - m.date > 600000;
        out.push({
            kind: "msg",
            m: m,
            last: last
        });
    }
    return out;
}

// "synced 2 min ago" from ms.
function ago(ms, now) {
    if (!ms)
        return "not synced yet";
    const s = Math.max(0, Math.round((now - ms) / 1000));
    if (s < 60)
        return "synced just now";
    if (s < 3600)
        return "synced " + Math.round(s / 60) + " min ago";
    if (s < 86400)
        return "synced " + Math.round(s / 3600) + " h ago";
    return "synced " + day(ms, now);
}

// Whether a conversation matches a search: its title, numbers or newest text.
function matches(c, titleText, q) {
    if (q === "")
        return true;
    const s = q.toLowerCase();
    return titleText.toLowerCase().includes(s) || (c.newest.addresses ?? []).some(a => a.includes(q)) || (c.newest.body ?? "").toLowerCase().includes(s);
}
