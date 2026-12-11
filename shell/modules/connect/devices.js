.pragma library

// The devices as the window shows them (CW1, shell decision 175): pure
// functions over the service's state (its devices come in its order: the
// main device, then the most recently in reach, or [connect] devices).

// KDE Connect's device types to glyphs.
const GLYPHS = {
    phone: "smartphone",
    tablet: "tablet_android",
    laptop: "laptop",
    desktop: "desktop_windows",
    tv: "tv"
};

function glyph(d) {
    if (d?.kind === "phone" && charging(d))
        return "mobile_charge";
    return GLYPHS[d?.kind] ?? "devices";
}

function paired(state) {
    return (state?.devices ?? []).filter(d => d.paired);
}

// In reach, not paired (a request from one of them shows as a banner).
function strangers(state) {
    return (state?.devices ?? []).filter(d => !d.paired && d.reachable);
}

function asking(d) {
    return d?.pairing === "incoming";
}

function requested(d) {
    return d?.pairing === "requested";
}

function requests(state) {
    return (state?.devices ?? []).filter(d => asking(d));
}

// The charge now (null: unknown or away).
function charge(d) {
    return d && d.reachable && d.battery ? d.battery.charge : null;
}

function charging(d) {
    return !!(d && d.reachable && d.battery && d.battery.charging);
}

const LOW = 15;

function low(d) {
    const c = charge(d);
    return c !== null && c <= LOW && !charging(d);
}

// "4F2A 91C7".
function key(d) {
    return String(d?.key ?? "").replace(/(.{4})(?=.)/g, "$1 ");
}

function ago(ms, now) {
    if (!ms)
        return "";
    const m = Math.max(0, Math.round((now - ms) / 60000));
    if (m < 1)
        return "just now";
    if (m < 60)
        return m + " min ago";
    const h = Math.round(m / 60);
    if (h < 24)
        return h + " h ago";
    const days = Math.round(h / 24);
    return days === 1 ? "yesterday" : days + " d ago";
}

function network(d) {
    const n = d?.network;
    if (!n)
        return "";
    const words = ["no signal", "weak", "fair", "good", "strong"];
    return n.kind + " · " + words[Math.max(0, Math.min(4, n.strength))];
}

// The header's and the sidebar's second line.
function status(d, now) {
    if (!d)
        return "";
    if (asking(d))
        return "Wants to pair";
    if (requested(d))
        return "Requested… accept on the " + noun(d);
    if (!d.paired)
        return d.reachable ? "In reach · not paired" : "Not paired · away";
    if (!d.reachable) {
        const a = ago(d.seen, now);
        return a ? "Unreachable · last seen " + a : "Unreachable";
    }
    return charging(d) ? "Charging" : "Reachable";
}

// "phone", "tablet", … for sentences.
function noun(d) {
    return {
        phone: "phone",
        tablet: "tablet",
        laptop: "laptop",
        desktop: "computer",
        tv: "TV"
    }[d?.kind] ?? "device";
}

// What it does: now when in reach, else what it offers (`has`).
function offers(d) {
    return (d?.reachable ? d.can : d?.has) ?? {};
}

// The tabs the device shows, as [page, glyph, name]: Messages only with SMS.
const TABS = [["overview", "dashboard", "Overview"], ["messages", "sms", "Messages"], ["files", "folder", "Files"], ["commands", "terminal", "Commands"], ["notifications", "notifications", "Notifications"], ["settings", "tune", "Settings"]];

function tabs(d) {
    if (!d?.paired)
        return [];
    const o = offers(d);
    return TABS.filter(t => t[0] !== "messages" || o.sms);
}

// The device's actions for Overview, as [id, glyph, name]: only what it offers.
function actions(d) {
    const o = offers(d);
    return [["ping", "notifications_active", "Ping", o.ping], ["ring", "ring_volume", "Find", o.ring], ["share", "upload_file", "Send file", o.share], ["messages", "sms", "Messages", o.sms], ["commands", "terminal", "Run", o.commands]].filter(a => a[3]).map(a => a.slice(0, 3));
}
