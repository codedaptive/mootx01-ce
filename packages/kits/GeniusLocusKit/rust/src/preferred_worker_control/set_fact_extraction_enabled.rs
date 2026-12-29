// preferred_worker_control/set_fact_extraction_enabled.rs — the one writer of
// whether fact extraction runs on an estate.

use crate::derivations::FactDerivationAdapter;
use crate::preferred_worker::FeaturePreference;
use crate::{coordinator::EstateCoordinator, handle::EstateHandle};

impl EstateCoordinator {
    /// Switch fact extraction on (`enabled` true) or off for `handle`'s estate.
    /// The one writer of the `enabled` flag of the estate's
    /// `feature_preference.fact-extraction` row, which the fact-extraction gate
    /// reads: `set_feature_preference` and `set_worker_preference_json` refuse a
    /// change of it, and the preferences table's `set_setting` refuses the key.
    ///
    /// Reads the stored row (an absent row reads as
    /// `FeaturePreference::absent`, disabled), sets `enabled`, keeps
    /// `desired_quality_profile` and `upgrade_policy`, and writes it back in
    /// the same transaction; `now_ms` stamps the row. It takes the write path
    /// `set_feature_preference` takes, so the validation, the errors (a stale
    /// handle, a quiesced or draining estate) and the census marks are the same.
    pub fn set_fact_extraction_enabled(&self, handle: &EstateHandle, enabled: bool, now_ms: i64) -> Result<(), String> {
        let task_id = FactDerivationAdapter::TASK_ID;
        self.store_feature_preference(handle, task_id, now_ms, &|stored| {
            Ok(FeaturePreference { task_id: task_id.to_string(), enabled, ..Self::decode_feature_preference(stored, task_id)? })
        })
    }
}
