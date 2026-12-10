//! The connect service: a client of kdeconnectd (`kdeconnect`), the socket
//! service around it (`service`) and the CLI (`cli`).

pub mod cli;
pub mod kdeconnect;
pub mod service;

#[cfg(test)]
mod fake;
#[cfg(test)]
mod tests;
