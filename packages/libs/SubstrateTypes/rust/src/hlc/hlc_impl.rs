use std::convert::TryInto;

use super::{HLCError, HLC};

impl HLC {
    /// All-zero clock: physical 0, logical 0, node 0.
    pub const ZERO: HLC = HLC {
        physical_time: 0,
        logical_count: 0,
        node_id: 0,
    };

    /// Build a clock from its three components. No validation.
    pub const fn new(physical_time: i64, logical_count: i32, node_id: i32) -> Self {
        Self { physical_time, logical_count, node_id }
    }

    /// Alias for `HLC::ZERO` in callable form.
    pub fn zero() -> Self { Self::ZERO }

    /// The successor of this clock: strictly greater than it, node id
    /// preserved. The carry rule lives only here; every counter-advancing
    /// branch of `HLCGenerator::send` and `receive` goes through it.
    ///
    /// - Logical count below `i32::MAX`: `(physical, logical + 1)`.
    /// - Logical count at `i32::MAX`: the counter carries into the next
    ///   millisecond, giving `(physical + 1, 0)`, so the physical part may
    ///   run ahead of the wall clock.
    /// - `(i64::MAX, i32::MAX)` has no representable successor: returns
    ///   `HLCError::CounterExhausted`.
    ///
    /// The counter is never wrapped or saturated: either would give a stamp
    /// that is not strictly greater than `self` (SPEC 5.2).
    pub fn advanced(self) -> Result<Self, HLCError> {
        if let Some(logical_count) = self.logical_count.checked_add(1) {
            return Ok(Self { logical_count, ..self });
        }
        // Counter at i32::MAX: carry into the physical part.
        let physical_time = self.physical_time.checked_add(1).ok_or(HLCError::CounterExhausted)?;
        Ok(Self { physical_time, logical_count: 0, ..self })
    }

    /// Physical time, converted from the canonical milliseconds-
    /// since-epoch representation to whole seconds.
    pub fn physical_seconds_since_epoch(self) -> i64 {
        self.physical_time / 1000
    }

    /// Pack to a compact 8-byte representation:
    ///
    ///   top 8 bits     = node_id (low 8 bits)
    ///   next 16 bits   = logical_count (low 16 bits)
    ///   bottom 40 bits = physical_time (low 40 bits)
    ///
    /// The 40 physical bits hold 2^40 ms, about 34.8 years. Current
    /// Unix-epoch milliseconds (~1.8e12) exceed that range, so packed()
    /// keeps only the low 40 bits and drops the high bits of present-day
    /// timestamps. The wire_bytes() / from_wire_bytes() pair (16 bytes)
    /// is the lossless format; packed() is the lossy compact form.
    pub fn packed(self) -> u64 {
        let node = (self.node_id as u64) & 0xFF;
        let logical = (self.logical_count as u64) & 0xFFFF;
        let phys = (self.physical_time as u64) & 0xFF_FFFF_FFFF;
        (node << 56) | (logical << 40) | phys
    }

    /// Recover an HLC from its 8-byte packed form. Not an exact inverse of
    /// `packed()`: the node field is sign-extended from 8 bits, so node
    /// values 128..255 come back as node_id - 256. physical_time is the
    /// 40-bit field read as non-negative, and logical_count is the 16-bit
    /// field read as 0..65535.
    pub fn from_packed(packed: u64) -> Self {
        let node = ((packed >> 56) & 0xFF) as i8 as i32;
        let logical = ((packed >> 40) & 0xFFFF) as i32;
        let phys = (packed & 0xFF_FFFF_FFFF) as i64;
        Self::new(phys, logical, node)
    }

    /// 16-byte little-endian wire format: 8 bytes physical_time,
    /// 4 bytes logical_count, 4 bytes node_id.
    pub fn wire_bytes(&self) -> [u8; 16] {
        let mut out = [0u8; 16];
        out[0..8].copy_from_slice(&self.physical_time.to_le_bytes());
        out[8..12].copy_from_slice(&self.logical_count.to_le_bytes());
        out[12..16].copy_from_slice(&self.node_id.to_le_bytes());
        out
    }

    /// Parse the 16-byte little-endian form written by `wire_bytes`.
    /// Errors if `bytes` is not exactly 16 bytes.
    pub fn from_wire_bytes(bytes: &[u8]) -> Result<Self, HLCError> {
        if bytes.len() != 16 {
            return Err(HLCError::InvalidWireLength(bytes.len()));
        }
        Ok(Self::new(
            i64::from_le_bytes(bytes[0..8].try_into().unwrap()),
            i32::from_le_bytes(bytes[8..12].try_into().unwrap()),
            i32::from_le_bytes(bytes[12..16].try_into().unwrap()),
        ))
    }
}
