//! `CoordinatorRecallLensLower::cohesion`: the content-cohesion lens.

use cognition_kit::run_contradiction;
use locus_kit::filter::RecallFrame;

use serving_lib::JsonValue;
use crate::v2::recall_lens::{V2RecallLensAdmission, V2RecallLensError, V2RecallLensRequest, V2RecallLensResult};
use super::{result, row, usize_value, CoordinatorRecallLensLower};

const COHESION_THRESHOLD: f32 = 1.5;

impl CoordinatorRecallLensLower {
    pub(super) fn cohesion(
        &self,
        admission: &V2RecallLensAdmission,
        request: &V2RecallLensRequest,
    ) -> Result<V2RecallLensResult, V2RecallLensError> {
        // The only existing typed lower engine for this operation is the
        // estate content-cohesion engine.  Dataset cohesion has a distinct
        // store-resolving path and is deliberately not misrouted here.
        if request.values.contains_key("dataset_id") {
            return Err(V2RecallLensError::Unavailable);
        }

        let coordinator = self.coordinator.lock().map_err(|_| ())?;
        let output = run_contradiction(
            &coordinator,
            &admission.estate_handle,
            RecallFrame::new(Vec::new()),
            COHESION_THRESHOLD,
            admission.now_millis,
        )
        .map_err(|_| ())?;

        Ok(result(
            request.operation,
            vec![row([
                ("considered", usize_value(output.considered)?),
                (
                    "outlier_memory_ids",
                    JsonValue::Array(output.outliers.into_iter().map(JsonValue::String).collect()),
                ),
            ])],
        ))
    }
}
