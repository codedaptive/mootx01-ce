//! An install key and where it came from.

use crate::InstallKeySource;

/// An install key and where it came from.
#[derive(Clone, PartialEq, Eq)]
pub struct LoadedInstallKey {
    /// The 32 raw key bytes. Never log them.
    pub key: Vec<u8>,
    /// Which custody path produced the key.
    pub source: InstallKeySource,
}

mod debug;
