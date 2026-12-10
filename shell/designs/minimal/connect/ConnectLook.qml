pragma Singleton

import Quickshell
import QtQuick
import "../../../core"
import ".."

// The messages window's sizes and the avatars' colours (PS1, decision 170),
// on Look's scale and Theme's roles only.
Singleton {
    readonly property size floatSize: Qt.size(1000, 680)
    readonly property real floatShare: 0.8
    readonly property size windowMin: Qt.size(400, 400)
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
}
