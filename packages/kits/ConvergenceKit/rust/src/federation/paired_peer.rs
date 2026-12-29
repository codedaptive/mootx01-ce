use super::*;

// ----- engine -----

/// A peer that has been explicitly paired via `pair()`. The engine only
/// pushes when at least one paired peer exists; without pairing, push
/// returns empty.
#[derive(Debug, Clone)]
pub struct PairedPeer {
    pub public_key: [u8; PUBLIC_KEY_LENGTH],
    pub family: crate::pairing::HyperplaneFamilySpec,
}
