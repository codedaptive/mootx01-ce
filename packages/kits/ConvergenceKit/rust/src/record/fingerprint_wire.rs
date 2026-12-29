use serde::{Deserialize, Serialize};
use substrate_types::fingerprint256::Fingerprint256;

/// Codable wrapper for Fingerprint256. Stable across encoders.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct FingerprintWire {
    pub block0: u64,
    pub block1: u64,
    pub block2: u64,
    pub block3: u64,
}

impl From<Fingerprint256> for FingerprintWire {
    fn from(f: Fingerprint256) -> Self {
        FingerprintWire {
            block0: f.block0,
            block1: f.block1,
            block2: f.block2,
            block3: f.block3,
        }
    }
}

impl From<FingerprintWire> for Fingerprint256 {
    fn from(w: FingerprintWire) -> Self {
        Fingerprint256::new(w.block0, w.block1, w.block2, w.block3)
    }
}
