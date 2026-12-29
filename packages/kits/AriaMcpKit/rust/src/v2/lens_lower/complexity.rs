//! `CoordinatorRecallLensLower::complexity`: the complexity lens.

use cognition_kit::run_complexity;
use locus_kit::filter::RecallFrame;

use serving_lib::JsonValue;
use crate::v2::recall_lens::{V2RecallLensAdmission, V2RecallLensError, V2RecallLensRequest, V2RecallLensResult};
use super::{CoordinatorRecallLensLower, optional_string, required_string, result, row, usize_value};

impl CoordinatorRecallLensLower {
    pub(super) fn complexity(
        &self,
        admission: &V2RecallLensAdmission,
        request: &V2RecallLensRequest,
    ) -> Result<V2RecallLensResult, V2RecallLensError> {
        if request.values.contains_key("dataset_id") {
            return Err(V2RecallLensError::Unavailable);
        }
        let field_a = required_string(request, "fieldA")?;
        let field_b = optional_string(request, "fieldB")?;
        if !["addedBy", "embeddingModelID", "room", "wing"].contains(&field_a)
            || field_b.is_some_and(|field| {
                !["addedBy", "embeddingModelID", "room", "wing"].contains(&field)
            })
        {
            return Err(V2RecallLensError::Unavailable);
        }
        let coordinator = self.coordinator.lock().map_err(|_| ())?;
        let output = run_complexity(
            &coordinator,
            &admission.estate_handle,
            RecallFrame::new(Vec::new()),
            field_a,
            field_b,
            admission.now_millis,
        )
        .map_err(|_| ())?;
        Ok(result(
            request.operation,
            vec![row([
                ("total_count", usize_value(output.total_count)?),
                (
                    "result",
                    JsonValue::Object(row([
                        (
                            "entropyA",
                            JsonValue::Double(output.result.entropy_a as f64),
                        ),
                        (
                            "entropyB",
                            output
                                .result
                                .entropy_b
                                .map(|value| JsonValue::Double(value as f64))
                                .unwrap_or(JsonValue::Null),
                        ),
                        (
                            "mutualInformation",
                            output
                                .result
                                .mutual_information
                                .map(|value| JsonValue::Double(value as f64))
                                .unwrap_or(JsonValue::Null),
                        ),
                    ])),
                ),
            ])],
        ))
    }
}
