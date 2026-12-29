//! `BruteForceIndex`: decoding Engrams from slot bytes and payloads.

use super::*;

impl BruteForceIndex {
    // --- Helpers (visible to the parent module) ---

    /// Extract the Engram from a 32-byte slot payload.
    ///
    /// The binary lane's canonical wire form (arch spec §2.1) is 32 bytes =
    /// 4×u64 little-endian. `Fingerprint256::from_le_bytes` interprets
    /// them in exactly this order. Do not reorder.
    pub(super) fn bytes_to_engram(bytes: &[u8]) -> Option<Engram> {
        if bytes.len() != 32 {
            return None;
        }
        // Decode 4×u64 little-endian from the 32-byte wire form.
        let b0 = u64::from_le_bytes(bytes[0..8].try_into().ok()?);
        let b1 = u64::from_le_bytes(bytes[8..16].try_into().ok()?);
        let b2 = u64::from_le_bytes(bytes[16..24].try_into().ok()?);
        let b3 = u64::from_le_bytes(bytes[24..32].try_into().ok()?);
        Some(Engram::new(b0, b1, b2, b3))
    }

    /// Extract the Engram from a VectorPayload (binary kind, 32 bytes).
    pub(super) fn payload_to_engram(payload: &VectorPayload) -> Result<Engram, SynapseKitError> {
        if payload.kind != VectorKind::Binary {
            return Err(SynapseKitError::InvalidPayload(format!(
                "BruteForceIndex: payload.kind must be Binary, got {:?}",
                payload.kind
            )));
        }
        if payload.bytes.len() != 32 {
            return Err(SynapseKitError::InvalidPayload(format!(
                "BruteForceIndex: binary payload must be 32 bytes, got {}",
                payload.bytes.len()
            )));
        }
        Self::bytes_to_engram(&payload.bytes).ok_or_else(|| {
            SynapseKitError::InvalidPayload("BruteForceIndex: could not decode Engram".into())
        })
    }
}
