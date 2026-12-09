//! The phone's storage as KDE Connect's SFTP plugin offers it: kdeconnectd
//! mounts it with sshfs on demand, under `$XDG_RUNTIME_DIR/<device id>`.

use serde::{Deserialize, Serialize};

/// The SFTP plugin's view of a device's storage.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Storage {
    /// sshfs runs and the files are under `mount_point`.
    pub mounted: bool,
    /// Where kdeconnectd mounts it (also while unmounted).
    pub mount_point: String,
    /// The phone's storages under the mount point (internal, SD card), as
    /// the phone named them; empty until the first mount.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub dirs: Vec<StorageDir>,
    /// Why the last mount failed; empty when it did not.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub error: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct StorageDir {
    /// An absolute path under the mount point.
    pub path: String,
    pub name: String,
}
