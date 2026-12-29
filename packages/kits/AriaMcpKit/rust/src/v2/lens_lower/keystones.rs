//! `CoordinatorRecallLensLower::keystones`: the keystones lens.

use std::collections::BTreeMap;

use cognition_kit::run_keystones;
use locus_kit::filter::RecallFrame;
use locus_kit::id_binding::{id_key, texts_id_spellings};

use serving_lib::JsonValue;
use crate::v2::recall_lens::{V2RecallLensAdmission, V2RecallLensError, V2RecallLensRequest, V2RecallLensResult};
use super::{CoordinatorRecallLensLower, DrawerFill, keystone_fill, required_string, result, RESULT_LIMIT, string_boolean, string_limit, structured_drawers_by_id_key_in_frame};

impl CoordinatorRecallLensLower {
    pub(super) fn keystones(
        &self,
        admission: &V2RecallLensAdmission,
        request: &V2RecallLensRequest,
    ) -> Result<V2RecallLensResult, V2RecallLensError> {
        let wing = required_string(request, "wing")?;
        let top_k = string_limit(request, "topK", 5, RESULT_LIMIT)?;
        let keystone_only = string_boolean(request, "keystoneOnly", false)?;
        let coordinator = self.coordinator.lock().map_err(|_| ())?;
        let keystones = run_keystones(
            &coordinator,
            &admission.estate_handle,
            wing,
            top_k,
            admission.now_millis as f64 / 1000.0,
        )
        .map_err(|_| ())?;

        // Dense-row hydration through both sensitivity gates. The adjective
        // ceiling keeps adjective-restricted drawers out of the map entirely;
        // the provenance axis is a separate bit field, so a provenance-restricted
        // drawer IS in the map, carrying a DrawerFill::Restricted verdict rather
        // than its fields. Keystones emits structured fields only for
        // DrawerFill::Admissible, so every other verdict yields a row of id and
        // centrality alone (indistinguishability rule). When the caller carries
        // an explicit sensitivity ceiling (the provider; never the public lane,
        // whose frame may carry its grant ceiling), hydration reads through the
        // admission frame and a ranked drawer it hides is dropped entirely, not
        // kept as a sparse row.
        let ceiling = self.maximum_sensitivity.is_some();
        let frame = if ceiling { admission.authorization_frame.clone() } else { RecallFrame::new(Vec::new()) };
        let ids: Vec<String> = keystones.iter().map(|k| k.id.clone()).collect();
        if super::super::report_withheld::enabled() {
            let mut frame = frame.clone();
            frame.hydration_level = locus_kit::filter::HydrationLevel::Structured;
            let counted = coordinator.hydrate_with_sensitivity_count(&admission.estate_handle, &texts_id_spellings(&ids), &frame)
                .map_err(|_| ())?;
            super::super::report_withheld::record(counted.withheld_by_sensitivity);
        }
        let hydrated = structured_drawers_by_id_key_in_frame(&coordinator, &admission.estate_handle, &ids, &frame, keystone_fill);

        // `keystoneOnly` applies after ranking and topK, so it can return fewer
        // than topK rows: only drawers whose operational IS_KEYSTONE bit is set.
        Ok(result(
            request.operation,
            keystones
                .into_iter()
                .filter(|keystone| match hydrated.get(&id_key(&keystone.id)) {
                    Some((_, is_keystone)) => !keystone_only || *is_keystone,
                    None => !ceiling && !keystone_only,
                })
                .map(|keystone| {
                    let mut r: BTreeMap<String, JsonValue> = BTreeMap::new();
                    r.insert("memory_id".to_owned(), JsonValue::String(keystone.id.clone()));
                    r.insert("centrality".to_owned(), JsonValue::Double(keystone.centrality));
                    // Dense fields: present only for admissible (non-gated) rows.
                    // Restricted/secret rows remain sparse (id + centrality only).
                    if let Some((DrawerFill::Admissible { raw_subject, raw_content, event_time }, _)) = hydrated.get(&id_key(&keystone.id)) {
                        // Emit subject with the NO_SUBJECT_MARKER filler and route
                        // bestSpan through the shared first-sentence helper.
                        r.insert("subject".to_owned(), JsonValue::String(
                            raw_subject.as_deref()
                                .unwrap_or(crate::result_composer::NO_SUBJECT_MARKER)
                                .to_owned(),
                        ));
                        let bs_norm = crate::result_composer::truncate_first_sentence(raw_content);
                        r.insert(
                            "best_span".to_owned(),
                            JsonValue::String(
                                if bs_norm.is_empty() { "-".to_owned() } else { bs_norm },
                            ),
                        );
                        r.insert("event_time".to_owned(), JsonValue::String(event_time.clone()));
                    }
                    r
                })
                .collect(),
        ))
    }
}
