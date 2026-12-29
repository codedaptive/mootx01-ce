//! `CoordinatorRecallLensLower::rhythm`: the rhythm lens.

use serving_lib::JsonValue;
use crate::v2::recall_lens::{V2RecallLensAdmission, V2RecallLensError, V2RecallLensRequest, V2RecallLensResult};
use super::{CoordinatorRecallLensLower, parse_iso8601_millis, required_string, result, row, usize_value};

impl CoordinatorRecallLensLower {
    pub(super) fn rhythm(
        &self,
        admission: &V2RecallLensAdmission,
        request: &V2RecallLensRequest,
    ) -> Result<V2RecallLensResult, V2RecallLensError> {
        let bit = required_string(request, "bit")?
            .parse::<usize>()
            .map_err(|_| ())?;
        let bucket_seconds = required_string(request, "bucketSeconds")?
            .parse::<i64>()
            .map_err(|_| ())?;
        let bucket_count = required_string(request, "bucketCount")?
            .parse::<usize>()
            .map_err(|_| ())?;
        let ending_at = parse_iso8601_millis(required_string(request, "endingAt")?).ok_or(())?;
        if bit > 255 || bucket_seconds < 1 || bucket_count == 0 {
            return Err(V2RecallLensError::Unavailable);
        }
        let coordinator = self.coordinator.lock().map_err(|_| ())?;
        let output = cognition_kit::rhythm_recipe::run_rhythm_from_estate(
            &coordinator,
            &admission.estate_handle,
            bit,
            bucket_seconds,
            bucket_count,
            ending_at,
            3,
        )
        .map_err(|_| ())?;
        let periods = output
            .periods
            .into_iter()
            .map(|period| {
                Ok(JsonValue::Object(row([
                    (
                        "period_seconds",
                        JsonValue::Integer(period.period_seconds as i64),
                    ),
                    (
                        "relative_magnitude",
                        JsonValue::Double(period.relative_magnitude),
                    ),
                ])))
            })
            .collect::<Result<Vec<_>, V2RecallLensError>>()?;
        Ok(result(
            request.operation,
            vec![row([
                ("bucket_count", usize_value(output.bucket_count)?),
                ("periods", JsonValue::Array(periods)),
            ])],
        ))
    }
}
