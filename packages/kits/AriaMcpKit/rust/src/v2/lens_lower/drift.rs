//! `CoordinatorRecallLensLower::drift`: the drift lens.

use cognition_kit::run_drift;
use locus_kit::filter::RecallFrame;

use serving_lib::JsonValue;
use crate::v2::recall_lens::{V2RecallLensAdmission, V2RecallLensError, V2RecallLensRequest, V2RecallLensResult};
use super::{CoordinatorRecallLensLower, parse_iso8601_millis, required_string, result, row, usize_value};

impl CoordinatorRecallLensLower {
    pub(super) fn drift(
        &self,
        admission: &V2RecallLensAdmission,
        request: &V2RecallLensRequest,
    ) -> Result<V2RecallLensResult, V2RecallLensError> {
        let split_at = parse_iso8601_millis(required_string(request, "splitAt")?).ok_or(())?;
        let coordinator = self.coordinator.lock().map_err(|_| ())?;
        let output = run_drift(
            &coordinator,
            &admission.estate_handle,
            RecallFrame::new(Vec::new()),
            split_at,
            admission.now_millis,
        )
        .map_err(|_| ())?;
        Ok(result(
            request.operation,
            vec![row([
                ("before_count", usize_value(output.before_count)?),
                ("after_count", usize_value(output.after_count)?),
                (
                    "drift",
                    JsonValue::Object(row([
                        (
                            "jensenShannon",
                            JsonValue::Double(output.drift.jensen_shannon as f64),
                        ),
                        (
                            "klDivergence",
                            JsonValue::Double(output.drift.kl_divergence as f64),
                        ),
                    ])),
                ),
            ])],
        ))
    }
}
