//! `MIHIndex`: construction and the band count.

use super::*;

impl MIHIndex {
    /// Create an empty MIH index with the given band count and default
    /// adaptive budget (max(n, 2^20) computed per query).
    pub fn new(band_count: MIHBandCount) -> Self {
        Self::new_with_budget(band_count, None)
    }

    /// Create an empty MIH index with an explicit mask budget override.
    ///
    /// Pass `Some(budget)` to fix the enumeration budget for this instance.
    /// Pass `None` to use the adaptive default: max(n, 2^20) per query.
    /// The override is useful in tests that must exercise the fallback path
    /// deterministically regardless of corpus size.
    pub fn new_with_budget(band_count: MIHBandCount, mask_budget: Option<usize>) -> Self {
        let m = band_count as u32;
        MIHIndex {
            m,
            sub_bits: band_count.sub_bits(),
            mask_budget,
            tables: vec![SubstringTable::default(); m as usize],
            slot_keys: Vec::new(),
            slot_codes: Vec::new(),
            slot_hashes: Vec::new(),
            slot_of: HashMap::new(),
            live_count: 0,
        }
    }

    /// Number of bands m (the index configuration).
    pub fn band_count(&self) -> u32 { self.m }
}
