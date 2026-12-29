//! `EstateCoordinator::encode_markers_on`: Whether the marker facility is recording (the
//! MOOTX01_ENCODE_MARKERS read-once flag) — exposed so the tool layer can gate marker writes
//! without duplicating the env read.

use super::*;

impl EstateCoordinator {
    /// Whether the marker facility is recording (the
    /// MOOTX01_ENCODE_MARKERS read-once flag) — exposed so the tool layer
    /// can gate marker writes without duplicating the env read.
    pub fn encode_markers_on(&self) -> bool {
        encode_markers_enabled()
    }
}
