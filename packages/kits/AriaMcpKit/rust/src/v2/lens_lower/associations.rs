//! `CoordinatorRecallLensLower::associations`: the associations lens.

use cognition_kit::run_association_rules;
use locus_kit::filter::RecallFrame;
use substrate_ml::association_rule_mining::MiningThresholds;

use serving_lib::JsonValue;
use crate::v2::recall_lens::{V2RecallLensAdmission, V2RecallLensError, V2RecallLensRequest, V2RecallLensResult};
use super::{CoordinatorRecallLensLower, positive_limit, result, RESULT_LIMIT, row, usize_value};

impl CoordinatorRecallLensLower {
    pub(super) fn associations(
        &self,
        admission: &V2RecallLensAdmission,
        request: &V2RecallLensRequest,
    ) -> Result<V2RecallLensResult, V2RecallLensError> {
        if request.values.contains_key("dataset_id") {
            return Err(V2RecallLensError::Unavailable);
        }
        let mut frame = RecallFrame::new(Vec::new());
        frame.limit = positive_limit(request, "limit", RESULT_LIMIT)?;
        let coordinator = self.coordinator.lock().map_err(|_| ())?;
        let output = run_association_rules(
            &coordinator,
            &admission.estate_handle,
            frame,
            MiningThresholds {
                min_support: 0.0,
                min_confidence: 0.0,
            },
            admission.now_millis,
        )
        .map_err(|_| ())?;
        let rules = output
            .rules
            .into_iter()
            .map(|rule| {
                JsonValue::Object(row([
                    ("antecedent", JsonValue::String(rule.antecedent)),
                    ("consequent", JsonValue::String(rule.consequent)),
                    ("support", JsonValue::Double(rule.support)),
                    ("confidence", JsonValue::Double(rule.confidence)),
                    ("lift", JsonValue::Double(rule.lift)),
                    ("conviction", JsonValue::Double(rule.conviction)),
                    ("leverage", JsonValue::Double(rule.leverage)),
                    (
                        "exemplarDrawerIDs",
                        JsonValue::Array(
                            rule.exemplar_drawer_ids
                                .into_iter()
                                .map(JsonValue::String)
                                .collect(),
                        ),
                    ),
                ]))
            })
            .collect();
        Ok(result(
            request.operation,
            vec![row([
                ("rules", JsonValue::Array(rules)),
                ("drawer_count", usize_value(output.drawer_count)?),
                ("label_overflow", JsonValue::Bool(output.label_overflow)),
            ])],
        ))
    }
}
