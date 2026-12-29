//! `CoordinatorRecallLensLower::node_motion`: the node-motion lens.

use genius_locus_kit::bridge_audit_event;
use locus_kit::adjectives::AdjectiveSensitivity;
use locus_kit::id_binding::id_spellings;

use serving_lib::JsonValue;
use crate::v2::recall_lens::{V2RecallLensAdmission, V2RecallLensError, V2RecallLensRequest, V2RecallLensResult};
use super::{CoordinatorRecallLensLower, required_uuid, result, row, usize_value};

impl CoordinatorRecallLensLower {
    pub(super) fn node_motion(
        &self,
        admission: &V2RecallLensAdmission,
        request: &V2RecallLensRequest,
    ) -> Result<V2RecallLensResult, V2RecallLensError> {
        let memory_uuid = required_uuid(request, "memory_id")?;
        let coordinator = self.coordinator.lock().map_err(|_| ())?;
        let estate = coordinator
            .estate_for(&admission.estate_handle)
            .map_err(|_| ())?;
        // Every storage spelling (`locus_kit::id_binding::id_spellings`).
        // Public v2 ids are canonical lowercase while the two ports store UUID
        // text in different letter cases, so a single-spelling lookup
        // resolves nothing on an estate written by the other port. The row id
        // reported is the spelling the row is stored under.
        let (memory_id, drawer) = id_spellings(&memory_uuid)
            .into_iter()
            .find_map(|spelling| {
                estate
                    .drawer_by_id(&spelling)
                    .ok()
                    .flatten()
                    .map(|drawer| (spelling, drawer))
            })
            .ok_or(())?;
        if drawer.tombstoned_at.is_some()
            || matches!(
                drawer.adjective_sensitivity(),
                AdjectiveSensitivity::Restricted | AdjectiveSensitivity::Secret
            )
        {
            return Err(V2RecallLensError::Unavailable);
        }
        let events = coordinator
            .audit_events(&admission.estate_handle, None, 50_000)
            .map_err(|_| ())?;
        let entries = events
            .iter()
            .filter(|event| event.row_id.0 == memory_uuid.as_u128())
            .flat_map(bridge_audit_event)
            .collect::<Vec<_>>();
        let row_id = genius_locus_kit::audit::log::EntryUUID(*memory_uuid.as_bytes());
        let motion = neuron_kit::diffusion::node_motion::fold(
            &entries,
            row_id,
            admission.now_millis,
            neuron_kit::diffusion::node_motion::DEFAULT_NODE_LAMBDA,
        );
        let anomaly = neuron_kit::diffusion::node_anomaly::classify(
            &motion,
            neuron_kit::diffusion::node_anomaly::DEFAULT_CHURN_THRESHOLD,
        );
        let anomaly_name = if anomaly.is_churning {
            "churning"
        } else if anomaly.reanchored {
            "reanchored"
        } else {
            "stable"
        };

        Ok(result(
            request.operation,
            vec![row([
                ("row_id", JsonValue::String(memory_id)),
                ("volatility", JsonValue::Double(motion.volatility)),
                ("event_count", usize_value(motion.event_count)?),
                (
                    "last_event_physical_ms",
                    motion
                        .last_event_physical_ms
                        .map(JsonValue::Integer)
                        .unwrap_or(JsonValue::Null),
                ),
                (
                    "anchor_trajectory",
                    JsonValue::Array(
                        motion
                            .anchor_trajectory
                            .iter()
                            .copied()
                            .map(|anchor| usize_value(anchor as usize).map_err(|_| V2RecallLensError::Unavailable))
                            .collect::<Result<Vec<_>, V2RecallLensError>>()?,
                    ),
                ),
                ("reanchored", JsonValue::Bool(motion.reanchored())),
                (
                    "current_anchor",
                    anomaly
                        .current_anchor
                        .map(|anchor| usize_value(anchor as usize))
                        .transpose()?
                        .unwrap_or(JsonValue::Null),
                ),
                ("anomaly", JsonValue::String(anomaly_name.to_owned())),
            ])],
        ))
    }
}
