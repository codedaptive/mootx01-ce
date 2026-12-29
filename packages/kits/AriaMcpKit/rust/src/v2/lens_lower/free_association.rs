//! `CoordinatorRecallLensLower::free_association`: the free-association lens.

use std::collections::BTreeMap;

use cognition_kit::run_free_association;
use locus_kit::filter::RecallFrame;
use locus_kit::id_binding::id_key;

use serving_lib::JsonValue;
use crate::v2::recall_lens::{V2RecallLensAdmission, V2RecallLensError, V2RecallLensRequest, V2RecallLensResult};
use super::{call_event_window, CoordinatorRecallLensLower, drawer_fill, DrawerFill, required_string, required_uuid, result, RESULT_LIMIT, string_limit, structured_drawers_by_id_key_in_frame, WALK_LENGTH_LIMIT};

impl CoordinatorRecallLensLower {
    pub(super) fn free_association(
        &self,
        admission: &V2RecallLensAdmission,
        request: &V2RecallLensRequest,
    ) -> Result<V2RecallLensResult, V2RecallLensError> {
        let wing = required_string(request, "wing")?;
        let seed_memory_id = required_uuid(request, "seed_memory_id")?.to_string();
        let walk_length = string_limit(request, "walkLength", 10_000, WALK_LENGTH_LIMIT)?;
        let result_limit = string_limit(request, "k", 10, RESULT_LIMIT)?;
        let coordinator = self.coordinator.lock().map_err(|_| ())?;
        let associations = run_free_association(
            &coordinator,
            &admission.estate_handle,
            wing,
            &seed_memory_id,
            walk_length,
            result_limit,
        )
        .map_err(|_| ())?;

        // Every row the AI picks from carries when its event happened:
        // one structured read for the walk's drawers.
        // The read also applies the call's start_date / end_date window: the
        // walk has no frame, so a drawer outside the window is absent from the
        // read and its row is dropped here.
        let window = call_event_window()?;
        let ids: Vec<String> = associations.iter().map(|a| a.drawer_id.clone()).collect();
        let structured = structured_drawers_by_id_key_in_frame(
            &coordinator, &admission.estate_handle, &ids,
            &RecallFrame::new(window.map(|w| w.filters()).unwrap_or_default()), drawer_fill);
        Ok(result(
            request.operation,
            associations
                .into_iter()
                .filter(|association| window.is_none()
                    || structured.contains_key(&id_key(&association.drawer_id)))
                .map(|association| {
                    let mut r: BTreeMap<String, JsonValue> = BTreeMap::new();
                    if let Some(DrawerFill::Admissible { event_time, .. }) = structured.get(&id_key(&association.drawer_id)) {
                        r.insert("event_time".to_owned(), JsonValue::String(event_time.clone()));
                    }
                    r.insert("memory_id".to_owned(), JsonValue::String(association.drawer_id));
                    r.insert("activation".to_owned(), JsonValue::Double(association.activation));
                    r
                })
                .collect(),
        ))
    }
}
