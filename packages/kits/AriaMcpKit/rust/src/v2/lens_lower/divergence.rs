//! `CoordinatorRecallLensLower::divergence`: the divergence lens.

use cognition_kit::try_run_estate_divergence;

use serving_lib::JsonValue;
use crate::v2::recall_lens::{V2RecallLensAdmission, V2RecallLensError, V2RecallLensRequest, V2RecallLensResult};
use super::{CoordinatorRecallLensLower, result, row, usize_value};

impl CoordinatorRecallLensLower {
    /// Room divergence between the selected estate and the comparison estate.
    /// A recall or room-name read failure in either estate is `Unavailable`
    /// (`lens_unavailable`), as the Swift lens answers.
    pub(super) fn divergence(
        &self,
        admission: &V2RecallLensAdmission,
        request: &V2RecallLensRequest,
    ) -> Result<V2RecallLensResult, V2RecallLensError> {
        let coordinator = self.coordinator.lock().map_err(|_| ())?;
        let comparison = Self::comparison_handle(&self.comparison_peers, admission.estate_id, request)?;
        let output = try_run_estate_divergence(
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
                ("a_count", usize_value(output.a_count)?),
                ("b_count", usize_value(output.b_count)?),
                (
                    "divergence",
                    JsonValue::Object(row([
                        (
                            "jensenShannon",
                            JsonValue::Double(output.divergence.jensen_shannon as f64),
                        ),
                        (
                            "klDivergence",
                            JsonValue::Double(output.divergence.kl_divergence as f64),
                        ),
                    ])),
                ),
            ])],
        ))
    }
}
