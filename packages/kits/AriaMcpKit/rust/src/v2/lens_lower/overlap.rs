//! `CoordinatorRecallLensLower::overlap`: the overlap lens.

use cognition_kit::run_mind_overlap;

use serving_lib::JsonValue;
use crate::v2::recall_lens::{V2RecallLensAdmission, V2RecallLensError, V2RecallLensRequest, V2RecallLensResult};
use super::{CoordinatorRecallLensLower, result, row};

impl CoordinatorRecallLensLower {
    /// Overlap of the selected estate and the comparison estate, read under
    /// the caller's authorization frame. A recall failure in either estate is
    /// `Unavailable` (`lens_unavailable`), as the Swift lens answers.
    pub(super) fn overlap(
        &self,
        admission: &V2RecallLensAdmission,
        request: &V2RecallLensRequest,
    ) -> Result<V2RecallLensResult, V2RecallLensError> {
        let coordinator = self.coordinator.lock().map_err(|_| ())?;
        let comparison = Self::comparison_handle(&self.comparison_peers, admission.estate_id, request)?;
        let output = run_mind_overlap(
            &coordinator,
            &admission.estate_handle,
            &comparison,
            || admission.authorization_frame.clone(),
            admission.now_millis,
        )
        .map_err(|_| V2RecallLensError::Unavailable)?;
        Ok(result(
            request.operation,
            vec![row([
                ("overlap", JsonValue::Double(output.overlap)),
                ("a_sufficient", JsonValue::Bool(output.a_sufficient)),
                ("b_sufficient", JsonValue::Bool(output.b_sufficient)),
            ])],
        ))
    }
}
