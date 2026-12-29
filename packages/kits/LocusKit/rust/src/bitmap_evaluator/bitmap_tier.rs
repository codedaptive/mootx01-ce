use super::*;
use super::bit_layout::*;

impl BitmapEvaluator {
    // -----------------------------------------------------------------
    // Bitmap-tier evaluation (§ 7.9.2 / § 7.9.3)
    // -----------------------------------------------------------------

    /// Tombstone exclusion is enforced here, independent of the chain:
    /// a row with `state == 33` (`State::Tombstoned`) never surfaces,
    /// even if the caller's chain would otherwise admit it. Per spec
    /// § 7.9.4.
    pub(super) fn evaluate_bitmap_tier(chain: &[Filter], adj: i64, op: i64, prov: i64) -> bool {
        let state_val = shift_extract(adj, ADJ_STATE_SHIFT, ADJ_STATE_MASK);
        if state_val == STATE_TOMBSTONE {
            return false;
        }
        chain.iter().all(|f| Self::evaluate_one(f, adj, op, prov))
    }
}
