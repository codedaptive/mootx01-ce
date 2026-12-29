//! `CoordinatorRecallLensLower::concepts`: the formal-concepts lens.

use cognition_kit::run_formal_concepts_receipt;
use locus_kit::filter::RecallFrame;
use substrate_ml::{concept_implications::ConceptImplications, formal_concept_analysis::{BoundedConceptMiner, ConceptCoverDeltas}};
use crate::v2::recall_lens::{V2RecallLensAdmission, V2RecallLensError, V2RecallLensRequest, V2RecallLensResult};
use serving_lib::JsonValue;
use super::{CoordinatorRecallLensLower, formal_attribute_value, positive_limit, result, RESULT_LIMIT, row, usize_value};

impl CoordinatorRecallLensLower {
    pub(super) fn concepts(
        &self,
        admission: &V2RecallLensAdmission,
        request: &V2RecallLensRequest,
    ) -> Result<V2RecallLensResult, V2RecallLensError> {
        let mut frame = RecallFrame::new(Vec::new());
        frame.limit = positive_limit(request, "recall_limit", RESULT_LIMIT)?;
        let max_concepts = positive_limit(request, "limit", RESULT_LIMIT)?.unwrap_or(20);
        let coordinator = self.coordinator.lock().map_err(|_| ())?;
        let receipt = run_formal_concepts_receipt(
            &coordinator,
            &admission.estate_handle,
            frame,
            BoundedConceptMiner::new(1, 8, max_concepts),
            admission.now_millis,
        )
        .map_err(|_| ())?;
        let concepts = receipt
            .raw_concepts
            .iter()
            .map(|concept| {
                let extent = concept
                    .extent
                    .iter()
                    .map(|row_id| {
                        receipt
                            .drawer_ids
                            .get(*row_id as usize)
                            .cloned()
                            .map(JsonValue::String)
                            .ok_or(V2RecallLensError::Unavailable)
                    })
                    .collect::<Result<Vec<_>, V2RecallLensError>>()?;
                Ok(JsonValue::Object(row([
                    (
                        "intent",
                        JsonValue::Array(
                            concept
                                .intent
                                .iter()
                                .map(formal_attribute_value)
                                .map(JsonValue::String)
                                .collect(),
                        ),
                    ),
                    ("extentDrawerIDs", JsonValue::Array(extent)),
                    ("support", usize_value(concept.support)?),
                    (
                        "stability",
                        concept
                            .stability
                            .map(JsonValue::Double)
                            .unwrap_or(JsonValue::Null),
                    ),
                ])))
            })
            .collect::<Result<Vec<_>, V2RecallLensError>>()?;
        let covered = ConceptCoverDeltas::covering(
            &receipt
                .raw_concepts
                .iter()
                .take(100)
                .cloned()
                .collect::<Vec<_>>(),
        );
        let cover_deltas = covered
            .cover_deltas
            .into_iter()
            .map(|delta| {
                JsonValue::Object(row([
                    (
                        "lowerIntent",
                        JsonValue::Array(
                            delta
                                .lower_intent
                                .iter()
                                .map(formal_attribute_value)
                                .map(JsonValue::String)
                                .collect(),
                        ),
                    ),
                    (
                        "addedAttributes",
                        JsonValue::Array(
                            delta
                                .added_attributes
                                .iter()
                                .map(formal_attribute_value)
                                .map(JsonValue::String)
                                .collect(),
                        ),
                    ),
                ]))
            })
            .collect();
        let implications = ConceptImplications::compute(&receipt.context, 200, 4);
        let implication_rows = implications
            .implications
            .into_iter()
            .map(|implication| {
                JsonValue::Object(row([
                    (
                        "premise",
                        JsonValue::Array(
                            implication
                                .premise
                                .iter()
                                .map(formal_attribute_value)
                                .map(JsonValue::String)
                                .collect(),
                        ),
                    ),
                    (
                        "conclusion",
                        JsonValue::Array(
                            implication
                                .conclusion
                                .iter()
                                .map(formal_attribute_value)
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
                ("concepts", JsonValue::Array(concepts)),
                ("drawer_count", usize_value(receipt.drawer_ids.len())?),
                ("cover_deltas", JsonValue::Array(cover_deltas)),
                ("implications", JsonValue::Array(implication_rows)),
                (
                    "implications_truncated",
                    JsonValue::Bool(implications.is_truncated),
                ),
            ])],
        ))
    }
}
