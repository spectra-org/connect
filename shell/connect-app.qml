//@ pragma UseQApplication
// The messages window: `qs -p shell/connect-app.qml` (`spectra-connect messages`).
// Its own Quickshell process: a shell restart or crash never closes it, and
// it needs no Spectra: it talks to the connect service and starts it when none
// answers. The shared kit comes from the QML kit (spectra-org/kit/qml)
// through the links in this directory. The app id is the Hyprland class
// (matches spectra-connect.desktop); SPECTRA_CONNECT_APP tells the module it is
// the app.
//@ pragma Env QT_QPA_PLATFORMTHEME=gtk3
//@ pragma Env SPECTRA_CONNECT_APP=1
//@ pragma AppId spectra-connect
//@ pragma ShellId spectra-connect
import Quickshell
import QtQuick

ShellRoot {
    LazyLoader {
        active: true
        source: "designs/" + (Quickshell.env("SPECTRA_DESIGN") || "minimal") + "/ConnectAppMain.qml"
    }
}
