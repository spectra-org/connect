//! What the connect service and its clients share: the model (devices, battery,
//! network, SMS), the config, the socket protocol, paths and how the service
//! is started. KDE Connect itself is the service's business.

pub mod config;
pub mod launch;
pub mod model;
pub mod paths;
pub mod protocol;

pub use config::Config;
pub use model::{ConnectState, Device};
