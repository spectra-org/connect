import QtQuick
import QtQuick.Layouts
import Quickshell
import "../../../../../core"
import "../../../../../modules/connect"
import "../../../../../modules/connect/devices.js" as D
import "../../.."
import "../../../blocks"
import "../.."
import ".."

// Pairing (CW1): a stranger in reach with Pair; while asked, both keys and
// the 30 s wait with Cancel; "Pair a new device…" lists every stranger, how
// to get KDE Connect on the other side, and Refresh.
//   device: the stranger (null: "Pair a new device…")
Column {
    id: root

    property var device: null
    readonly property var list: device ? [device] : Devices.strangers

    spacing: Look.space.md

    Label {
        visible: root.device === null
        width: root.width
        role: "body"
        color: Theme.onSurfaceVariant
        wrapMode: Text.Wrap
        text: "Devices with KDE Connect on the same network show here. On a phone or tablet: the KDE Connect app (F-Droid, Google Play, App Store); on a computer: KDE Connect or GSConnect."
    }
    Repeater {
        model: root.list
        PageCard {
            id: card
            required property var modelData
            readonly property bool asks: D.asking(modelData)
            readonly property bool asked: D.requested(modelData) || Devices.pairing === modelData.id
            readonly property bool keyShown: asks || asked
            width: root.width
            icon: D.glyph(modelData)
            title: modelData.name + " · " + D.status(modelData, Devices.now)
            Label {
                visible: !card.keyShown
                Layout.fillWidth: true
                role: "body"
                wrapMode: Text.Wrap
                text: "Pairing lets it send files, notifications and its battery here, and you ring it and send to it."
            }
            Label {
                visible: card.keyShown
                role: "body"
                text: card.asks ? "It asks to pair: check that it shows the same key" : "Check that it shows the same key"
            }
            Label {
                visible: card.keyShown && !!card.modelData.key
                Layout.fillWidth: true
                horizontalAlignment: Text.AlignHCenter
                role: "headline"
                tabular: true
                text: D.key(card.modelData)
            }
            Label {
                visible: card.asked
                role: "bodySmall"
                color: Theme.onSurfaceVariant
                text: "Accept it on the " + D.noun(card.modelData) + "; waits " + Devices.pairingLeft + " s more, then gives up."
            }
            Row {
                spacing: Look.space.sm
                Button {
                    visible: card.asks
                    text: "Accept"
                    onClicked: Devices.answer(card.modelData.id, true)
                }
                Button {
                    visible: card.asks
                    kind: "tonal"
                    text: "Reject"
                    onClicked: Devices.answer(card.modelData.id, false)
                }
                Button {
                    visible: !card.asked && !card.asks
                    icon: "add_link"
                    text: "Pair"
                    onClicked: Devices.pair(card.modelData.id)
                }
                Button {
                    visible: card.asked
                    kind: "tonal"
                    text: "Cancel"
                    onClicked: Devices.cancelPairing()
                }
            }
        }
    }
    Label {
        visible: root.device === null && root.list.length === 0
        width: root.width
        role: "body"
        text: "No device in reach that isn't paired."
    }
    Button {
        visible: root.device === null
        kind: "tonal"
        icon: "refresh"
        text: "Refresh"
        onClicked: Devices.refresh()
    }
}
