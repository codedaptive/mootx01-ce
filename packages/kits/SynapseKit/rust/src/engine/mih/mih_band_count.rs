//! `MIHBandCount`: the allowed band counts m.

// ── Allowed m values ────────────────────────────────────────────────────────

/// Conformance-restricted band counts (§1.7 note).
/// Restricting to {4,8,16,32} keeps sub_bits ∈ {64,32,16,8} and ensures
/// each band lies within one u64 word.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MIHBandCount {
    M4  = 4,
    M8  = 8,
    M16 = 16,
    M32 = 32,
}

impl MIHBandCount {
    /// Bits per band: 256 / m.
    pub fn sub_bits(self) -> u32 {
        256 / self as u32
    }
}
