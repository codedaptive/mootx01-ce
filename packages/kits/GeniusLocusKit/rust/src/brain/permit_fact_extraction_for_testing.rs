//! Test seam: switch fact extraction on for one estate. Compiled only under
//! `cfg(test)` or the `test-seams` feature.

use crate::{EstateCoordinator, EstateHandle};

impl EstateCoordinator {
    /// The test-only switch; the shipped build never calls it. Switches the
    /// estate's `feature_preference.fact-extraction` row enabled for `handle`
    /// through `set_fact_extraction_enabled`, the row the fact-extraction gate
    /// (`fact_extraction_permitted`) reads; `now_ms` stamps the row.
    pub fn permit_fact_extraction_for_testing(&self, handle: &EstateHandle, now_ms: i64) -> Result<(), String> {
        self.set_fact_extraction_enabled(handle, true, now_ms)
    }
}
