//! Bit assignments for `PersistedCountsReference::flags`.

use crate::corpus_provider_counts_store::PersistedCountsReference;

// ASSIGNED BITS: never change a value, never reuse a position.
// bit 0:      FLAG_SUBSUMED
// bits 1-62:  reserved
// bit 63:     never assigned (the i64 sign bit)
impl PersistedCountsReference {
    /// A training snapshot included this content before its delayed
    /// queue/direct admission committed, so that admission must not fold the
    /// same canonical content twice.
    pub const FLAG_SUBSUMED: i64 = 1 << 0;

    pub fn is_subsumed(&self) -> bool {
        self.flags & Self::FLAG_SUBSUMED != 0
    }
}
