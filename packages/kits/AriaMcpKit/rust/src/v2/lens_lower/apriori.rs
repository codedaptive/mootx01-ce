//! `CoordinatorRecallLensLower::apriori`: the apriori lens.

use cognition_kit::run_apriori_rules;
use substrate_ml::apriori_mining::AprioriThresholds;

use serving_lib::JsonValue;
use crate::v2::recall_lens::{V2RecallLensAdmission, V2RecallLensError, V2RecallLensRequest, V2RecallLensResult};
use super::{CoordinatorRecallLensLower, positive_limit, result, RESULT_LIMIT, row, usize_value};

impl CoordinatorRecallLensLower {
    pub(super) fn apriori(
        &self,
        admission: &V2RecallLensAdmission,
        request: &V2RecallLensRequest,
    ) -> Result<V2RecallLensResult, V2RecallLensError> {
        let limit = positive_limit(request, "limit", RESULT_LIMIT)?.unwrap_or(20);
        let coordinator = self.coordinator.lock().map_err(|_| ())?;
        let mut output = run_apriori_rules(
            &coordinator,
            &admission.estate_handle,
            AprioriThresholds::new(0.0, 0.0, 1.0, 3),
        )
        .map_err(|_| ())?;
        output.rules.truncate(limit);
        let rules = output
            .rules
            .into_iter()
            .map(|rule| {
                JsonValue::Object(row([
                    (
                        "antecedent",
                        JsonValue::Array(
                            rule.antecedent
                                .into_iter()
                                .map(|item| {
                                    JsonValue::String(format!("{}:{}", item.field, item.value))
                                })
                                .collect(),
                        ),
                    ),
                    (
                        "consequent",
                        JsonValue::String(format!(
                            "{}:{}",
                            rule.consequent.field, rule.consequent.value
                        )),
                    ),
                    ("support", JsonValue::Double(rule.support)),
                    ("confidence", JsonValue::Double(rule.confidence)),
                    ("lift", JsonValue::Double(rule.lift)),
                    (
                        "evidenceCount",
                        usize_value(rule.evidence_count).unwrap_or(JsonValue::Null),
                    ),
                ]))
            })
            .collect();
        Ok(result(
            request.operation,
            vec![row([("rules", JsonValue::Array(rules))])],
        ))
    }
}
