//! The connect service: a client of kdeconnectd (`kdeconnect`) and of the
//! file chooser portal (`portal`), the socket service around them
//! (`service`) and the CLI (`cli`).

pub mod cli;
pub mod kdeconnect;
pub mod portal;
pub mod service;

#[cfg(test)]
mod fake;
#[cfg(test)]
mod tests;
