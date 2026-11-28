//! TS3 Core - Protocol layer for TeamSpeak 3
//! Provides unified client trait with tsclient-rs primary and tsclientlib fallback

pub mod types;
pub mod client;

pub use types::*;
pub use client::*;