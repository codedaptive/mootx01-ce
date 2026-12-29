use crate::error::LocusKitError;
use substrate_types::count_vector::CountVector256;

use super::NodeBundleStore;

impl NodeBundleStore {
    // -------------------------------------------------------------
    // Wire encoding
    // -------------------------------------------------------------

    /// Encode a count-vector's 256 counts as little-endian `u32`,
    /// exactly 1024 bytes. `n` is stored in its own column, not here.
    pub fn encode_counts(cv: &CountVector256) -> Vec<u8> {
        let mut out = Vec::with_capacity(256 * 4);
        for &c in cv.counts().iter() {
            out.extend_from_slice(&c.to_le_bytes());
        }
        out
    }

    /// Decode 1024 little-endian `u32` bytes plus the member count `n`
    /// back into a count-vector. Returns `LocusKitError::InvalidContent` on
    /// length mismatch, so a corrupt row is a validation error rather than a
    /// panic.
    pub fn decode_counts(data: &[u8], n: u32) -> Result<CountVector256, LocusKitError> {
        if data.len() != 256 * 4 {
            return Err(LocusKitError::InvalidContent(format!(
                "node_bundles counts blob must be exactly 1024 bytes, got {}",
                data.len()
            )));
        }
        let mut counts = [0u32; 256];
        for (j, slot) in counts.iter_mut().enumerate() {
            let off = j * 4;
            *slot = u32::from_le_bytes([data[off], data[off + 1], data[off + 2], data[off + 3]]);
        }
        Ok(CountVector256::from_parts(counts, n))
    }
}
