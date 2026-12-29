//! commands/required_models/package.rs — one line of the list.

use super::Pin;

/// One line of the list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Package {
    pub id: String,
    /// `apple` (the Swift port) or `linux` (this port).
    pub platform: String,
    pub release_tag: String,
    pub asset: String,
    /// The release asset's sha256.
    pub sha256: String,
    pub pins: Vec<Pin>,
}
