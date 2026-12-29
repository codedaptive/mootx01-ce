//! The one place that decides whether fact-extraction work runs or is owed on
//! an estate: the estate's `feature_preference.fact-extraction` row. Off by
//! default (ADR 0224): an absent row keeps it shut, and a stored
//! `fact_extraction = "on"` never opens it.

use crate::coordinator::{EstateCoordinator, GeniusLocusKitError};
use crate::EstateHandle;

impl EstateCoordinator {
    /// Whether fact-extraction work may run on `handle`: the `enabled` flag of
    /// the estate's `feature_preference.fact-extraction` row, false when the
    /// row is absent. The I-27 `fact_extraction` setting is not read here, so
    /// a stored `"on"` keeps the gate shut. A stale handle fails with
    /// `EstateNotOpen` from the registry lookup, before the row is read.
    pub(crate) fn fact_extraction_permitted(&self, handle: &EstateHandle) -> Result<bool, GeniusLocusKitError> {
        self.feature_enabled(handle, "fact-extraction")
    }
}
