//! Inherent impl of `ConflictSignature`: its stable identity.

use super::{sha256_hex, ConflictSignature};

impl ConflictSignature {
    /// Identity input before hashing, domain-separated by the `dcp1|`
    /// prefix (SUBSTRATEML_SPEC §5.27, Canonical serialization).
    pub fn stable_id_input(&self) -> String {
        format!(
            "dcp1|{}@{}|{}|{}|{}|{}|{}",
            self.rule_id,
            self.rule_version,
            self.key,
            self.dimension,
            self.value.canonical_bytes(),
            self.source_drawer_id,
            self.validity.canonical_bytes()
        )
    }

    /// SHA-256 of the identity input, lowercase hex.
    pub fn stable_id(&self) -> String {
        sha256_hex(&self.stable_id_input())
    }
}
