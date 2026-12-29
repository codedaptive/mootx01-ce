//! `MIHIndex`: appending and retiring slots, and decoding a payload's Engram.

use super::*;

impl MIHIndex {
    // ── Helpers (visible to the parent module) ───────────────────────────────

    /// Give `key` the next slot, record its code and content hash, and
    /// post the slot under every band.
    pub(super) fn append_record(&mut self, key: VectorRecordKey, engram: Engram) {
        let slot = self.slot_keys.len() as u32;
        for t in 0..self.m {
            let sub = extract_band(&engram, t, self.sub_bits);
            self.tables[t as usize].insert(sub, slot);
        }
        self.slot_hashes.push(super::super::fnv1a64(&engram.wire_bytes()));
        self.slot_of.insert(key.clone(), slot);
        self.slot_keys.push(key);
        self.slot_codes.push(engram);
        self.live_count += 1;
    }

    /// Drop `slot` from every band and from the live map. Its vectors keep
    /// their entry so slots stay dense; no posting names it, so no search
    /// reaches it.
    pub(super) fn retire_slot(&mut self, slot: u32) {
        let engram = self.slot_codes[slot as usize].clone();
        for t in 0..self.m {
            let sub = extract_band(&engram, t, self.sub_bits);
            self.tables[t as usize].remove(sub, slot);
        }
        self.slot_of.remove(&self.slot_keys[slot as usize]);
        self.live_count -= 1;
    }

    /// Decode a 32-byte binary payload to an Engram.
    pub(super) fn payload_to_engram(payload: &VectorPayload) -> Result<Engram, SynapseKitError> {
        if payload.kind != VectorKind::Binary {
            return Err(SynapseKitError::InvalidPayload(format!(
                "MIHIndex: payload.kind must be Binary, got {:?}", payload.kind
            )));
        }
        if payload.bytes.len() != 32 {
            return Err(SynapseKitError::InvalidPayload(format!(
                "MIHIndex: binary payload must be 32 bytes, got {}", payload.bytes.len()
            )));
        }
        // 4×u64 little-endian from the 32-byte wire form (§2.1 canonical layout).
        let b0 = u64::from_le_bytes(payload.bytes[0..8].try_into().unwrap());
        let b1 = u64::from_le_bytes(payload.bytes[8..16].try_into().unwrap());
        let b2 = u64::from_le_bytes(payload.bytes[16..24].try_into().unwrap());
        let b3 = u64::from_le_bytes(payload.bytes[24..32].try_into().unwrap());
        Ok(Engram::new(b0, b1, b2, b3))
    }
}
