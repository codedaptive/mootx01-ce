//! `CoordinatorRecallLensLower::anticipate`: the anticipate lens.

use cognition_kit::run_anticipate;
use locus_kit::drawer_operational::ContentKind;
use locus_kit::filter::RecallFrame;

use serving_lib::JsonValue;
use crate::v2::recall_lens::{V2RecallLensAdmission, V2RecallLensError, V2RecallLensRequest, V2RecallLensResult};
use super::{content_kind, CoordinatorRecallLensLower, positive_limit, required_string, result, row};

impl CoordinatorRecallLensLower {
    pub(super) fn anticipate(
        &self,
        admission: &V2RecallLensAdmission,
        request: &V2RecallLensRequest,
    ) -> Result<V2RecallLensResult, V2RecallLensError> {
        let target_kind = content_kind(required_string(request, "targetKind")?)?;
        if target_kind == ContentKind::Dataset {
            return Err(V2RecallLensError::Unavailable);
        }
        let limit = positive_limit(request, "limit", 5)?.unwrap_or(5);
        let coordinator = self.coordinator.lock().map_err(|_| ())?;
        let predictions = run_anticipate(
            &coordinator,
            &admission.estate_handle,
            RecallFrame::new(Vec::new()),
            target_kind.raw_value() as u8,
            limit,
            1,
            admission.now_millis,
        )
        .map_err(|_| ())?;
        Ok(result(
            request.operation,
            predictions
                .into_iter()
                .map(|prediction| {
                    row([
                        ("action", JsonValue::Integer(i64::from(prediction.action))),
                        (
                            "success_rate",
                            JsonValue::Double(prediction.success_rate as f64),
                        ),
                        ("count", JsonValue::Integer(i64::from(prediction.count))),
                    ])
                })
                .collect(),
        ))
    }
}
