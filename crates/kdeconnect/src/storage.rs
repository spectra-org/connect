//! The phone's storage: KDE Connect's SFTP plugin (plugins/sftp/sftpplugin.h).
//! kdeconnectd mounts it with sshfs under `$XDG_RUNTIME_DIR/<id>`;
//! `mounted` / `unmounted` signals tell when that changed.

use std::collections::HashMap;

use spectra_connect_core::model::{Storage, StorageDir};
use zbus::OwnedVariant;

use super::{Kdc, iface, plugin, plugin_path};

impl Kdc {
    /// What the plugin says now: mounted, where, the phone's folders and
    /// the last mount error.
    pub async fn storage(&self, id: &str) -> Storage {
        let p = plugin_path(id, plugin::SFTP);
        let mounted: bool = self
            .call(&p, iface::SFTP, "isMounted", &())
            .await
            .unwrap_or(false);
        let mount_point: String = self
            .call(&p, iface::SFTP, "mountPoint", &())
            .await
            .unwrap_or_default();
        let dirs: HashMap<String, OwnedVariant> = self
            .call(&p, iface::SFTP, "getDirectories", &())
            .await
            .unwrap_or_default();
        let error: String = self
            .call(&p, iface::SFTP, "getMountError", &())
            .await
            .unwrap_or_default();
        Storage {
            mounted,
            mount_point,
            dirs: storage_dirs(dirs),
            error: if mounted { String::new() } else { error },
        }
    }

    /// Mounts it and waits until sshfs runs or failed (kdeconnectd's own
    /// timeout): true when mounted.
    pub async fn mount(&self, id: &str) -> zbus::Result<bool> {
        let p = plugin_path(id, plugin::SFTP);
        self.call(&p, iface::SFTP, "mountAndWait", &()).await
    }

    /// Why the last mount failed.
    pub async fn mount_error(&self, id: &str) -> String {
        let p = plugin_path(id, plugin::SFTP);
        self.call(&p, iface::SFTP, "getMountError", &())
            .await
            .unwrap_or_default()
    }

    pub async fn unmount(&self, id: &str) -> zbus::Result<()> {
        let p = plugin_path(id, plugin::SFTP);
        self.send(&p, iface::SFTP, "unmount", &()).await
    }
}

/// getDirectories: `{path: name}` (a QVariantMap of strings), by path.
fn storage_dirs(m: HashMap<String, OwnedVariant>) -> Vec<StorageDir> {
    let mut out: Vec<StorageDir> = m
        .into_iter()
        .map(|(path, v)| StorageDir {
            name: String::try_from(v).unwrap_or_else(|_| path.clone()),
            path,
        })
        .collect();
    out.sort_by(|a, b| a.path.cmp(&b.path));
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use zbus::Variant;

    #[test]
    fn directories_by_path() {
        let m = HashMap::from([
            (
                "/r/p/sd".to_owned(),
                OwnedVariant::try_from(Variant::from("SD card")).unwrap(),
            ),
            (
                "/r/p/internal".to_owned(),
                OwnedVariant::try_from(Variant::from("Internal")).unwrap(),
            ),
        ]);
        let d = storage_dirs(m);
        assert_eq!(
            d.iter().map(|d| (&*d.path, &*d.name)).collect::<Vec<_>>(),
            [("/r/p/internal", "Internal"), ("/r/p/sd", "SD card")]
        );
    }
}
