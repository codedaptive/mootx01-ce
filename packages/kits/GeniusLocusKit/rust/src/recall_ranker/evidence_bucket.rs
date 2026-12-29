// evidence_bucket: the Evidence bucket index of a 1-based rank.

use super::{EVIDENCE_BUCKETS, EVIDENCE_UNRANKED_BUCKET};

/// The `Evidence` bucket index of a 1-based rank (0 = unranked).
pub fn evidence_bucket(rank: usize) -> usize {
    if rank == 0 { return EVIDENCE_UNRANKED_BUCKET; }
    EVIDENCE_BUCKETS.iter().position(|(lo, hi)| (*lo..=*hi).contains(&rank)).unwrap_or(EVIDENCE_BUCKETS.len())
}
