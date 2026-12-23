//! The fakes the tests run against: kdeconnectd (the adapter crate's) and
//! the file chooser portal (the kit's).

pub use spectra_kdeconnect::fake::*;
pub use spectra_portal::fake::{Answer, Asked, FakePortal};
