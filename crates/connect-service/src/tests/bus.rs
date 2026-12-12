//! The private bus the tests run on (the adapter crate's, `fake::bus`).

macro_rules! bus_or_skip {
    () => {
        match spectra_kdeconnect::fake::bus::private_bus() {
            Some(b) => b,
            None => {
                eprintln!("no dbus-daemon on PATH: skipped");
                return;
            }
        }
    };
}
pub(crate) use bus_or_skip;
pub use spectra_kdeconnect::fake::bus::PrivateBus;
