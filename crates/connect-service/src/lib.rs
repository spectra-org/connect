//! The connect service: a client of kdeconnectd (`kdeconnect`, the adapter
//! crate) and of the file chooser portal (the kit's `spectra-portal`), the
//! socket service around them (`service`) and the CLI (`cli`).

pub use spectra_kdeconnect as kdeconnect;

pub mod cli;
pub mod service;

#[cfg(test)]
mod fake;
#[cfg(test)]
mod tests;
