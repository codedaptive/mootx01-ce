// derive_chunk_hlc.rs: `BundleStore::derive_chunk_hlc`, the upgrade's full-width stamp derivation.

use super::BundleStore;
use substrate_types::hlc::HLC;

impl BundleStore {
    /// Derives a full-width chunk stamp for `mootx01 upgrade` (R-322 items 2-3).
    /// Lifts the packed physical bits to the epoch nearest `created_at_millis`, choosing
    /// the lower candidate on a tie, then caps at `now_millis` and clamps to `i64`.
    /// Logical count and the signed node byte come directly from the packed bits.
    pub fn derive_chunk_hlc(packed: u64, created_at_millis: i64, now_millis: i64) -> HLC {
        // Packed physical time repeats every 2^40 ms. Euclidean division finds the
        // lower candidate even for negative timestamps; i128 keeps both neighbors exact.
        const PERIOD: i128 = 1_i128 << 40;
        let physical = i128::from(packed & ((1_u64 << 40) - 1));
        let reference = i128::from(created_at_millis);
        let mut candidate = physical + (reference - physical).div_euclid(PERIOD) * PERIOD;
        if reference - candidate > PERIOD / 2 {
            candidate += PERIOD;
        }
        HLC::new(
            candidate
                .min(i128::from(now_millis))
                .clamp(i128::from(i64::MIN), i128::from(i64::MAX)) as i64,
            ((packed >> 40) & 0xFFFF) as i32,
            ((packed >> 56) as u8) as i8 as i32,
        )
    }
}
