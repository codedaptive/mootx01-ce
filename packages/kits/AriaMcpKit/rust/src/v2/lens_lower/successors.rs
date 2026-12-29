//! `CoordinatorRecallLensLower::successors`: the successors lens.

use std::collections::BTreeMap;

use cognition_kit::run_tunnel_successor;
use locus_kit::filter::RecallFrame;
use locus_kit::id_binding::{id_key, id_spellings};

use serving_lib::JsonValue;
use crate::v2::recall_lens::{V2RecallLensAdmission, V2RecallLensError, V2RecallLensRequest, V2RecallLensResult};
use super::{call_event_window, CoordinatorRecallLensLower, drawer_fill, DrawerFill, positive_limit, required_string, required_uuid, result, RESULT_LIMIT, structured_drawers_by_id_key_in_frame, usize_value};

impl CoordinatorRecallLensLower {
    pub(super) fn successors(
        &self,
        admission: &V2RecallLensAdmission,
        request: &V2RecallLensRequest,
    ) -> Result<V2RecallLensResult, V2RecallLensError> {
        let wing = required_string(request, "wing")?;
        let anchor_uuid = required_uuid(request, "anchor_memory_id")?;
        let mut anchor_id = anchor_uuid.to_string();
        let limit = positive_limit(request, "limit", RESULT_LIMIT)?.unwrap_or(5);
        let coordinator = self.coordinator.lock().map_err(|_| ())?;
        // The recipe compares endpoint text exactly. Resolve identity at this
        // boundary and carry stored text, without adding a new admission gate.
        // A missing anchor retains the recipe's caller-text traversal; a failed
        // read follows the existing lens-unavailable error path.
        let estate = coordinator.estate_for(&admission.estate_handle).map_err(|_| ())?;
        for spelling in id_spellings(&anchor_uuid) {
            if let Some(drawer) = estate.drawer_by_id(&spelling).map_err(|_| ())? {
                anchor_id = drawer.id;
                break;
            }
        }
        let successors = run_tunnel_successor(
            &coordinator,
            &admission.estate_handle,
            wing,
            &anchor_id,
            limit,
        )
        .map_err(|_| ())?;
        // Every row the AI picks from carries when its event happened.
        // The read also applies the call's start_date /
        // end_date window: the tunnel walk has no frame, so a drawer outside
        // the window is absent from the read and its row is dropped here.
        let window = call_event_window()?;
        let ids: Vec<String> = successors.iter().map(|s| s.id.clone()).collect();
        let structured = structured_drawers_by_id_key_in_frame(
            &coordinator, &admission.estate_handle, &ids,
            &RecallFrame::new(window.map(|w| w.filters()).unwrap_or_default()), drawer_fill);
        Ok(result(
            request.operation,
            successors
                .into_iter()
                .filter(|successor| window.is_none()
                    || structured.contains_key(&id_key(&successor.id)))
                .map(|successor| {
                    let mut r: BTreeMap<String, JsonValue> = BTreeMap::new();
                    if let Some(DrawerFill::Admissible { event_time, .. }) = structured.get(&id_key(&successor.id)) {
                        r.insert("event_time".to_owned(), JsonValue::String(event_time.clone()));
                    }
                    r.insert("id".to_owned(), JsonValue::String(successor.id));
                    r.insert("weight".to_owned(), usize_value(successor.weight).unwrap_or(JsonValue::Null));
                    r
                })
                .collect(),
        ))
    }
}
