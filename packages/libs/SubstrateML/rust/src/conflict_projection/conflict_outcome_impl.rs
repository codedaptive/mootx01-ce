//! Inherent impl of `ConflictOutcome`: the coordinate digest.

use super::{sha256_hex, ConflictOutcome};

impl ConflictOutcome {
    /// Coordinate digest for redacted rendering (SUBSTRATEML_SPEC §5.27,
    /// Canonical serialization, `dcp1|coord|<key>|<dimension>`): the restricted
    /// line names the coordinate only through this digest — never the
    /// key, dimension, or value digests (enum domains are small, so
    /// value digests are guessable).
    pub fn coordinate_digest(&self) -> String {
        sha256_hex(&format!("dcp1|coord|{}|{}", self.key, self.dimension))
    }
}
