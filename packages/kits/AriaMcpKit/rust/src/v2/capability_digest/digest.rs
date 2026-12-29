//! `capability_digest`; named `digest.rs`, not `capability_digest.rs`, so the
//! folder module does not repeat its own name (clippy `module_inception`).

use sha2::{Digest, Sha256};

use super::{canonical_capability_bytes, CapabilityOperationDefinition};

/// Produce the lowercase SHA-256 digest for the effective capability contract.
pub fn capability_digest(definitions: &[CapabilityOperationDefinition]) -> String {
    let digest = Sha256::digest(canonical_capability_bytes(definitions));
    digest.iter().map(|byte| format!("{byte:02x}")).collect()
}
