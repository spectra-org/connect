//@ pragma UseQApplication
// The messages window: `qs -p shell/phone-app.qml` (`spectra-phone messages`).
// Its own Quickshell process: a shell restart or crash never closes it, and
// it needs no Spectra: it talks to the phone service and starts it when none
// answers. The shared kit comes from the QML kit (spectra-org/kit/qml)
// through the links in this directory. The app id is the Hyprland class
// (matches spectra-phone.desktop); SPECTRA_PHONE_APP tells the module it is
// the app.
//@ pragma Env QT_QPA_PLATFORMTHEME=gtk3
//@ pragma Env SPECTRA_PHONE_APP=1
//@ pragma AppId spectra-phone
//@ pragma ShellId spectra-phone
import Quickshell
import QtQuick

ShellRoot {
    LazyLoader {
        active: true
        source: "designs/" + (Quickshell.env("SPECTRA_DESIGN") || "minimal") + "/PhoneAppMain.qml"
    }
}
