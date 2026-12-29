//! `CoordinatorRecallLensLower::constellation`: the constellation lens.

use cognition_kit::run_constellation;
use locus_kit::filter::RecallFrame;
use locus_kit::id_binding::id_key;

use serving_lib::JsonValue;
use crate::v2::recall_lens::{V2RecallLensAdmission, V2RecallLensError, V2RecallLensRequest, V2RecallLensResult};
use super::{call_event_window, CoordinatorRecallLensLower, drawer_fill, required_string, result, row, structured_drawers_by_id_key_in_frame};

impl CoordinatorRecallLensLower {
    pub(super) fn constellation(
        &self,
        admission: &V2RecallLensAdmission,
        request: &V2RecallLensRequest,
    ) -> Result<V2RecallLensResult, V2RecallLensError> {
        let wing = required_string(request, "wing")?;
        let coordinator = self.coordinator.lock().map_err(|_| ())?;
        let constellation = run_constellation(
            &coordinator,
            &admission.estate_handle,
            wing,
            admission.now_millis as f64 / 1000.0,
        )
        .map_err(|_| ())?;
        // The call's start_date / end_date window: the
        // community walk has no frame, so the window is applied at hydration
        // and a member whose event happened outside it leaves its community;
        // an emptied community is dropped.
        let mut communities = constellation.communities;
        if let Some(window) = call_event_window()? {
            let ids: Vec<String> = communities.iter().flatten().cloned().collect();
            let in_window = structured_drawers_by_id_key_in_frame(
                &coordinator, &admission.estate_handle, &ids, &RecallFrame::new(window.filters()), drawer_fill);
            communities = communities
                .into_iter()
                .map(|community| community.into_iter()
                    .filter(|id| in_window.contains_key(&id_key(id)))
                    .collect::<Vec<_>>())
                .filter(|community| !community.is_empty())
                .collect();
        }

        Ok(result(
            request.operation,
            communities
                .into_iter()
                .map(|community| {
                    row([(
                        "memory_ids",
                        JsonValue::Array(community.into_iter().map(JsonValue::String).collect()),
                    )])
                })
                .collect(),
        ))
    }
}
