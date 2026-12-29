//! `CoordinatorRecallLensLower::partial_cue`: the partial-cue lens.

use std::collections::BTreeMap;
use cognition_kit::{run_partial_cue_recall, CueMode};
use crate::v2::{codec::V2InvalidArgument, recall_lens::{V2RecallLensAdmission, V2RecallLensError, V2RecallLensRequest, V2RecallLensResult}};
use serving_lib::JsonValue;
use super::{call_event_window, CoordinatorRecallLensLower, drawer_fill, DrawerFill, optional_string, positive_limit, required_uuid, result, structured_drawers_by_id_in_frame};

impl CoordinatorRecallLensLower {
    pub(super) fn partial_cue(
        &self,
        admission: &V2RecallLensAdmission,
        request: &V2RecallLensRequest,
    ) -> Result<V2RecallLensResult, V2RecallLensError> {
        let anchor_id = required_uuid(request, "anchor_memory_id")?.to_string();
        let limit = positive_limit(request, "limit", 5)?.unwrap_or(5);
        // Decode optional mode argument; absent defaults to FeelsLike.
        // Enum validation happens at decode time (recall_lens/v2_recall_lens_request_decode.rs) so only
        // the three known values can reach this path.
        let cue_mode = match optional_string(request, "mode")? {
            None | Some("feelsLike") => CueMode::FeelsLike,
            Some("aboutThis") => CueMode::AboutThis,
            Some("fromThen") => CueMode::FromThen,
            // Callers can construct V2RecallLensRequest directly (all fields are pub),
            // bypassing decode. Map the unknown mode to the same invalid-argument
            // diagnostic the decode path raises so the caller receives INVALID_PARAMS
            // rather than a silent lens_unavailable refusal.
            Some(unknown) => return Err(V2RecallLensError::InvalidArgument(
                V2InvalidArgument::new("$.mode", format!("Unknown mode '{}'. Valid: feelsLike, aboutThis, fromThen.", crate::v2::codec::echo(unknown)))
                    .allowed(["feelsLike", "aboutThis", "fromThen"].map(str::to_owned))
                    .correction("Use \"feelsLike\", \"aboutThis\", or \"fromThen\"."),
            )),
        };
        // The call's start_date / end_date window rides
        // the authorization frame, so it bounds the recalled set before the
        // cue match, not the rows after it.
        let mut cue_frame = admission.authorization_frame.clone();
        cue_frame.filter_chain.extend(call_event_window()?.map(|w| w.filters()).unwrap_or_default());
        let coordinator = self.coordinator.lock().map_err(|_| ())?;
        let matches = run_partial_cue_recall(
            &coordinator,
            &admission.estate_handle,
            cue_frame.clone(),
            &anchor_id,
            cue_mode,
            limit,
            admission.now_millis,
        )
        .map_err(|_| ())?;

        // Dense-row hydration through both sensitivity gates. An
        // adjective-restricted drawer is absent from the map. A
        // provenance-restricted or provenance-secret one is present, carrying a
        // DrawerFill verdict instead of its fields, and this surface turns that
        // verdict into the sensitivity marker in the subject slot with no
        // bestSpan. An undeclared raw decodes to Secret and carries the
        // secret marker.
        let ids: Vec<String> = matches.iter().map(|m| m.id.clone()).collect();
        super::super::report_withheld::recall(&coordinator, &admission.estate_handle,
            cue_frame.clone(), admission.now_millis)?;
        let structured = structured_drawers_by_id_in_frame(
            &coordinator, &admission.estate_handle, &ids, &cue_frame, drawer_fill);

        let estate = coordinator
            .estate_for(&admission.estate_handle)
            .map_err(|_| ())?;
        let drawers = matches
            .iter()
            .map(|matched| {
                let drawer = estate
                    .drawer_by_id(&matched.id)
                    .map_err(|_| ())?
                    .ok_or(())?;
                Ok(drawer)
            })
            .collect::<Result<Vec<_>, V2RecallLensError>>()?;
        let parent_node_ids: Vec<String> = drawers
            .iter()
            .map(|drawer| drawer.parent_node_id.clone())
            .collect();
        let node_names = coordinator.try_resolve_drawer_node_names(
            &admission.estate_handle,
            &parent_node_ids,
        ).map_err(|_| ())?;
        let rows = matches
            .into_iter()
            .zip(drawers)
            .map(|(matched, drawer)| {
                let mut r: BTreeMap<String, JsonValue> = BTreeMap::new();
                r.insert("memory_id".to_owned(), JsonValue::String(matched.id.clone()));
                r.insert(
                    "event_time".to_owned(),
                    JsonValue::String(crate::result_composer::iso8601_flex(drawer.event_time)),
                );
                r.insert("score".to_owned(), JsonValue::Double(matched.score));
                // Dense fields: the four-arm privacy projection, so both ports agree on what
                // a provenance-gated partial-cue row looks like.
                match structured.get(&matched.id) {
                    Some(DrawerFill::Admissible { raw_subject, raw_content, .. }) => {
                        // Admissible: emit subject when present, omit the key when None.
                        // NO_SUBJECT_MARKER must NOT reach the wire here.
                        if let Some(subj) = raw_subject.as_deref() {
                            r.insert("subject".to_owned(), JsonValue::String(subj.to_owned()));
                        }
                        let bs_norm = crate::result_composer::truncate_first_sentence(raw_content);
                        let subj_norm = raw_subject.as_deref()
                            .map(|s| crate::result_composer::normalize_value(s))
                            .unwrap_or_default();
                        if !bs_norm.is_empty() && bs_norm != subj_norm {
                            r.insert("best_span".to_owned(), JsonValue::String(bs_norm));
                        }
                        if let Some(ssc_facts) = drawer.ssc_facts.as_deref() {
                            r.insert(
                                "ssc_facts".to_owned(),
                                JsonValue::String(ssc_facts.to_owned()),
                            );
                        }
                        if let Some((_, room)) = node_names.get(&drawer.parent_node_id) {
                            r.insert("room".to_owned(), JsonValue::String(room.clone()));
                        }
                    }
                    Some(DrawerFill::Restricted) => {
                        // Decoded Restricted. Emit restricted marker as subject; best_span
                        // absent (subject = ResultComposer.restrictedMarker, bestSpan = nil).
                        r.insert(
                            "subject".to_owned(),
                            JsonValue::String(
                                crate::result_composer::RESTRICTED_MARKER.to_owned(),
                            ),
                        );
                    }
                    Some(DrawerFill::Secret) => {
                        // Decoded Secret (raw 48 or undeclared). Emit secret marker as subject; best_span
                        // absent (subject = ResultComposer.secretMarker, bestSpan = nil).
                        r.insert(
                            "subject".to_owned(),
                            JsonValue::String(
                                crate::result_composer::SECRET_MARKER.to_owned(),
                            ),
                        );
                    }
                    None => {
                        // Drawer not in the admissible set: no subject, no
                        // best_span (subject nil, bestSpan nil).
                    }
                }
                Ok(r)
            })
            .collect::<Result<Vec<_>, V2RecallLensError>>()?;
        Ok(result(request.operation, rows))
    }
}
