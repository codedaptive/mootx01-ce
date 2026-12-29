//! `EstateCoordinator::with_identity_folder`: Set the host's per-user identity folder before
//! opening durable federating estates.

use super::*;

impl EstateCoordinator {
    /// Set the host's per-user identity folder before opening durable federating estates.
    /// Non-federating opens never contact this folder; ephemeral provisions use memory.
    pub fn with_identity_folder(mut self, identity_folder: PathBuf) -> Self {
        self.identity_folder = Some(identity_folder);
        self
    }
}
