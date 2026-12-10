//! What a client asks of a device. kdeconnectd queues a packet for the
//! phone and answers at once: an `Ok` says it took the request, not that the
//! phone got it.

use super::{Kdc, device_path, iface, plugin, plugin_path};

impl Kdc {
    /// A notification on the phone; empty: KDE Connect's "Ping!".
    pub async fn ping(&self, id: &str, message: &str) -> zbus::Result<()> {
        // sendPing() and sendPing(s) are overloads; an empty message is the same as none.
        let p = plugin_path(id, plugin::PING);
        self.send(&p, iface::PING, "sendPing", &(message,)).await
    }

    pub async fn ring(&self, id: &str) -> zbus::Result<()> {
        let p = plugin_path(id, plugin::FIND);
        self.send(&p, iface::FIND, "ring", &()).await
    }

    /// A `file://` URL sends the file; anything else goes as a link.
    pub async fn share_url(&self, id: &str, url: &str) -> zbus::Result<()> {
        let p = plugin_path(id, plugin::SHARE);
        self.send(&p, iface::SHARE, "shareUrl", &(url,)).await
    }

    pub async fn share_text(&self, id: &str, text: &str) -> zbus::Result<()> {
        let p = plugin_path(id, plugin::SHARE);
        self.send(&p, iface::SHARE, "shareText", &(text,)).await
    }

    pub async fn run_command(&self, id: &str, key: &str) -> zbus::Result<()> {
        let p = plugin_path(id, plugin::COMMANDS);
        self.send(&p, iface::COMMANDS, "triggerCommand", &(key,))
            .await
    }

    pub async fn request_pairing(&self, id: &str) -> zbus::Result<()> {
        self.send(&device_path(id), iface::DEVICE, "requestPairing", &())
            .await
    }

    pub async fn accept_pairing(&self, id: &str) -> zbus::Result<()> {
        self.send(&device_path(id), iface::DEVICE, "acceptPairing", &())
            .await
    }

    /// Rejects the phone's request, or cancels ours.
    pub async fn cancel_pairing(&self, id: &str) -> zbus::Result<()> {
        self.send(&device_path(id), iface::DEVICE, "cancelPairing", &())
            .await
    }

    pub async fn unpair(&self, id: &str) -> zbus::Result<()> {
        self.send(&device_path(id), iface::DEVICE, "unpair", &())
            .await
    }
}
