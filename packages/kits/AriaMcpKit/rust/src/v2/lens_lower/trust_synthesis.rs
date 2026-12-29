//! `CoordinatorRecallLensLower::trust_synthesis`: the trust-synthesis lens.

use std::collections::BTreeMap;

use cognition_kit::run_trust_grounded_synthesis;
use locus_kit::filter::RecallFrame;
use locus_kit::id_binding::id_key;

use serving_lib::JsonValue;
use crate::v2::recall_lens::{V2RecallLensAdmission, V2RecallLensError, V2RecallLensRequest, V2RecallLensResult};
use super::{CoordinatorRecallLensLower, DrawerFill, positive_limit, result, RESULT_LIMIT, row, structured_drawers_by_id, usize_value};

impl CoordinatorRecallLensLower {
    pub(super) fn trust_synthesis(
        &self,
        admission: &V2RecallLensAdmission,
        request: &V2RecallLensRequest,
    ) -> Result<V2RecallLensResult, V2RecallLensError> {
        let mut frame = RecallFrame::new(Vec::new());
        frame.limit = positive_limit(request, "limit", RESULT_LIMIT)?;
        // Synthesis and the companion share the full-hydration primary frame.
        let mut counted_frame = frame.clone();
        counted_frame.hydration_level = locus_kit::filter::HydrationLevel::Full;
        let coordinator = self.coordinator.lock().map_err(|_| ())?;
        let output = run_trust_grounded_synthesis(
            &coordinator,
            &admission.estate_handle,
            frame,
            None,
            admission.now_millis,
            &std::collections::HashMap::new(),
        )
        .map_err(|_| ())?;
        let context = JsonValue::Object(row([
            ("summary", JsonValue::String(output.context.summary)),
            (
                "patterns",
                JsonValue::Array(
                    output
                        .context
                        .patterns
                        .into_iter()
                        .map(JsonValue::String)
                        .collect(),
                ),
            ),
            (
                "successRate",
                JsonValue::Double(output.context.success_rate as f64),
            ),
            (
                "averageReward",
                JsonValue::Double(output.context.average_reward as f64),
            ),
            (
                "recommendations",
                JsonValue::Array(
                    output
                        .context
                        .recommendations
                        .into_iter()
                        .map(JsonValue::String)
                        .collect(),
                ),
            ),
            (
                "keyInsights",
                JsonValue::Array(
                    output
                        .context
                        .key_insights
                        .into_iter()
                        .map(JsonValue::String)
                        .collect(),
                ),
            ),
        ]));
        super::super::report_withheld::recall(&coordinator, &admission.estate_handle, counted_frame, admission.now_millis)?;
        // Dense-row hydration for ranked IDs through both sensitivity gates.
        // An adjective-restricted drawer is absent from the map; a
        // provenance-restricted one is present carrying a non-Admissible
        // verdict. Only DrawerFill::Admissible yields dense fields here, so
        // every other verdict produces a row of id alone.
        let structured = structured_drawers_by_id(
            &coordinator,
            &admission.estate_handle,
            &output.ranked_ids,
        );
        let ranked_id_rows: Vec<JsonValue> = output
            .ranked_ids
            .iter()
            .map(|id| {
                if let Some(DrawerFill::Admissible { raw_subject, raw_content, event_time }) = structured.get(&id_key(id)) {
                    let mut obj: BTreeMap<String, JsonValue> = BTreeMap::new();
                    obj.insert("id".to_owned(), JsonValue::String(id.clone()));
                    // Emit subject with the NO_SUBJECT_MARKER filler and route
                    // bestSpan through the shared first-sentence helper.
                    obj.insert("subject".to_owned(), JsonValue::String(
                        raw_subject.as_deref()
                            .unwrap_or(crate::result_composer::NO_SUBJECT_MARKER)
                            .to_owned(),
                    ));
                    let bs_norm = crate::result_composer::truncate_first_sentence(raw_content);
                    obj.insert(
                        "best_span".to_owned(),
                        JsonValue::String(
                            if bs_norm.is_empty() { "-".to_owned() } else { bs_norm },
                        ),
                    );
                    obj.insert("event_time".to_owned(), JsonValue::String(event_time.clone()));
                    JsonValue::Object(obj)
                } else {
                    // Gated (restricted/secret) row: id only.
                    let mut obj: BTreeMap<String, JsonValue> = BTreeMap::new();
                    obj.insert("id".to_owned(), JsonValue::String(id.clone()));
                    JsonValue::Object(obj)
                }
            })
            .collect();

        Ok(result(
            request.operation,
            vec![row([
                ("context", context),
                ("ranked_ids", JsonValue::Array(ranked_id_rows)),
                ("high_trust_count", usize_value(output.high_trust_count)?),
            ])],
        ))
    }
}
