pragma Singleton

import Quickshell
import QtQuick
import "../../../core"
import ".."

// The Connect window's sizes (CW1, decision 175; the Messages page PS1,
// 170), the avatars' colours and the devices' tones, on Look's scale and
// Theme's roles only.
Singleton {
    readonly property size floatSize: Qt.size(1200, 760)
    readonly property real floatShare: 0.8
    readonly property size windowMin: Qt.size(560, 420)
    readonly property int sidebar: 240
    // Below this window width the sidebar shows only the glyphs.
    readonly property int sidebarNarrow: 900
    readonly property int sidebarSlim: Look.control.lg + 2 * Look.space.md
    readonly property int deviceGlyph: Look.control.md
    readonly property int pageMax: 880
    readonly property int bigKey: Look.type.headline.size
    // Below this the two panes become one (the list, then the thread).
    readonly property int narrow: 880
    readonly property int listWidth: 320
    readonly property int header: Look.control.lg
    readonly property int status: Look.control.sm
    readonly property int row: Look.launcherRowHeight
    readonly property int avatar: Look.control.md
    readonly property int avatarSmall: Look.control.sm
    readonly property int pad: Look.space.lg
    readonly property int threadPad: Look.space.xl
    readonly property int dot: Look.space.sm
    readonly property real bubbleShare: 0.7
    readonly property int bubbleRadius: Look.radiusNormal
    // A run's corner towards its side.
    readonly property int bubbleTail: Look.space.xs
    readonly property var avatarColors: [Theme.mauve, Theme.peach, Theme.green, Theme.blue, Theme.yellow, Theme.teal, Theme.pink]

    // A device's glyph and charge tone: away outline, charging primary, low peach.
    function tone(d: var): color {
        if (!d || !d.reachable)
            return Theme.outline;
        if (d.battery?.charging)
            return Theme.primary;
        return d.battery && d.battery.charge <= 15 ? Theme.peach : Theme.onSurfaceVariant;
    }
}
