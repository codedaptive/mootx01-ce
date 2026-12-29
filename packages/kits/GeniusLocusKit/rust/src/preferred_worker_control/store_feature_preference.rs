// preferred_worker_control/store_feature_preference.rs — the one write path of a
// `feature_preference.<taskId>` row, shared by the feature-preference setters.

use crate::brain::duty_queue::DutyKind;
use crate::estate_preference_table::EstateSettingKeys;
use crate::preferred_worker::FeaturePreference;
use crate::{coordinator::EstateCoordinator, handle::EstateHandle};

impl EstateCoordinator {
    /// Write the `feature_preference.<task_id>` row as `next` makes it from the
    /// stored row's text (`None` when absent), reading and writing in one
    /// transaction so no other write lands between the two; `now_ms` stamps it.
    /// The result is validated (a bounded upgrade policy) before it is
    /// written; a refusal from `next` or a failed validation writes nothing.
    /// An empty task is refused first, then a stale handle and a quiesced or
    /// draining estate (`worker_preference_table`). A write marks the
    /// fact-extraction and lattice-score censuses for a recount. Called by
    /// `set_feature_preference` and `set_fact_extraction_enabled`.
    pub(super) fn store_feature_preference(
        &self, handle: &EstateHandle, task_id: &str, now_ms: i64,
        next: &dyn Fn(Option<String>) -> Result<FeaturePreference, String>,
    ) -> Result<(), String> {
        if task_id.is_empty() {return Err("empty task".into());}
        let estate_id = uuid::Uuid::from_bytes(handle.estate_uuid).to_string();
        self.worker_preference_table(handle)?.update_setting(
            &format!("{}{task_id}", EstateSettingKeys::FEATURE_PREFERENCE_PREFIX), now_ms, &|stored| {
                let preference = next(stored)?;
                preference.upgrade_policy.validate(task_id, &estate_id)?;
                serde_json::to_string(&preference).map_err(|e| e.to_string())
            })?;
        self.duty_batch_ran(handle, DutyKind::FactExtraction);
        self.duty_batch_ran(handle, DutyKind::LatticeScore);
        Ok(())
    }
}
