//! `execute_recall`: one typed recall or lens request, run and rendered.
//!
//! Past 150 lines: one function whose lens, composed and recall paths share
//! one tool, admission and refusal set; splitting it would need a logic edit.

use super::*;

/// One typed recall or lens request. `maximum_sensitivity` bounds the lens
/// and selected-signal authorization frame. `explicit_ceiling` is a caller's
/// own ceiling (the first-party provider's; `None` on the public lane): it
/// bounds precise recall and scopes the keystones lens to its frame. The other
/// recall verbs take neither.
pub(crate) fn execute_recall(request: crate::v2::recall_lens::V2RecallLensRequest, registry: &crate::estate_registry::EstateRegistry, meta: &crate::v2::render::V2ResultMeta, now_millis: i64, maximum_sensitivity: Option<locus_kit::adjectives::AdjectiveSensitivity>, explicit_ceiling: Option<locus_kit::adjectives::AdjectiveSensitivity>, reference_expansion_limits: ReferenceExpansionLimits) -> Result<serde_json::Value, JSONRPCError> {
    use crate::v2::recall_lens::{V2PreciseRecallFailure, V2RecallLensOperation};
    let tool = request.operation.tool_name();
    let selected_signal = request.operation == V2RecallLensOperation::RecallShaped && request.selected_signal().is_some();
    let is_lens = matches!(
        request.operation,
        V2RecallLensOperation::LensKeystones
            | V2RecallLensOperation::LensConstellation
            | V2RecallLensOperation::LensFreeAssociation
            | V2RecallLensOperation::LensBias
            | V2RecallLensOperation::LensCohesion
            | V2RecallLensOperation::LensContradiction
            | V2RecallLensOperation::LensThemeWeather
            | V2RecallLensOperation::LensLatentThemes
            | V2RecallLensOperation::LensDrift
            | V2RecallLensOperation::LensTrustSynthesis
            | V2RecallLensOperation::LensPartialCue
            | V2RecallLensOperation::LensAnticipate
            | V2RecallLensOperation::LensNodeMotion
            | V2RecallLensOperation::LensSuccessors
            | V2RecallLensOperation::LensOverlap
            | V2RecallLensOperation::LensDivergence
            | V2RecallLensOperation::LensAssociations
            | V2RecallLensOperation::LensConcepts
            | V2RecallLensOperation::LensApriori
            | V2RecallLensOperation::LensMoment
            | V2RecallLensOperation::LensRhythm
            | V2RecallLensOperation::LensPrecedence
            | V2RecallLensOperation::LensComplexity
    );
    if request.estate_id.is_some_and(|id| id != selected_memory_list_estate_id(registry)) {
        return Ok(crate::v2::render::refusal(
            tool,
            &crate::v2::render::V2OperationalRefusal {
                code: if is_lens { "lens_unavailable" } else { "invalid_argument" }.into(),
                message: "The requested estate is not available to this caller.".into(),
                retryable: false,
                recovery: None,
            },
            meta,
        ));
    }
    if selected_signal || is_lens {
        use crate::v2::recall_lens::{V2RecallLensError, V2RecallLensLower};
        let mut authorization_frame = locus_kit::filter::RecallFrame::new(
            maximum_sensitivity.map(locus_kit::filter::Filter::SensitivityAtMost)
                .into_iter().collect());
        authorization_frame.hydration_level = locus_kit::filter::HydrationLevel::Full;
        let admission = crate::v2::recall_lens::V2RecallLensAdmission {
            estate_id: selected_memory_list_estate_id(registry),
            estate_handle: registry.default.handle.clone(),
            caller_binding: registry.server_identity.clone(),
            authorization_generation: format!(
                "selected-v2-public:{}:{}",
                selected_memory_list_estate_id(registry).hyphenated(),
                registry.server_identity,
            ),
            authorization_frame,
            now_millis,
        };
        // The comparison lenses may read only the registered peers (the extras);
        // mounted estates share the coordinator but are not addressable.
        let comparison_peers = registry.extras.values().map(|estate| estate.handle).collect();
        let lower = crate::v2::lens_lower::CoordinatorRecallLensLower::new(
            Arc::clone(&registry.default.coord),
            comparison_peers,
        )
        .with_maximum_sensitivity(explicit_ceiling);
        return match lower.execute(&admission, &request) {
            Ok(result) => {
                let data = crate::v2::lens_lower::project_data(&result)
                    .map_err(|_| JSONRPCError::new(JSONRPCErrorCode::INTERNAL_ERROR, "typed lens projection failed"))?;
                let compact_text = if selected_signal {
                    format!("Returned {} selected signal result(s).", data["items"].as_array().map_or(0, Vec::len))
                } else {
                    "Returned a direct typed lens result.".to_owned()
                };
                crate::v2::render::success(
                    tool,
                    &data,
                    meta,
                    &compact_text,
                ).map_err(jsonrpc_internal)
            }
            // Decode diagnostics have already returned before estate admission.
            // Any remaining lower validation failure is a runner refusal.
            Err(V2RecallLensError::InvalidArgument(error)) => Ok(recall_argument_refusal(tool, error, meta)),
            Err(V2RecallLensError::Unavailable) if selected_signal => Ok(recall_unavailable_refusal(tool, meta)),
            Err(V2RecallLensError::Unavailable) => Ok(crate::v2::render::refusal(
                tool,
                &crate::v2::render::V2OperationalRefusal {
                    code: "lens_unavailable".into(),
                    message: "The requested lens operation is unavailable in the selected estate.".into(),
                    retryable: false,
                    recovery: None,
                },
                meta,
            )),
            Err(V2RecallLensError::OutcomeUnverified(_)) => Ok(crate::v2::render::refusal(
                tool,
                &crate::v2::render::V2OperationalRefusal {
                    code: "outcome_unverified".into(),
                    message: "The lens outcome could not be revalidated.".into(),
                    retryable: false,
                    recovery: None,
                },
                meta,
            )),
        };
    }
    let coordinator = registry.default.coord.lock().map_err(|_| {
        JSONRPCError::new(
            JSONRPCErrorCode::INTERNAL_ERROR,
            "selected estate coordinator lock poisoned",
        )
    })?;
    // moot_recall_composed reports its per-stage counts in the envelope meta
    // (`meta.composed`) rather than in the data, so it renders on its own.
    if request.operation == V2RecallLensOperation::RecallComposed {
        return match crate::v2::recall_lens::execute_composed_recall(&coordinator, &registry.default.handle, &request, now_millis) {
            Ok(composed) => {
                let text = format!("Returned {} composed recall result(s).", composed.results.len());
                let mut rendered = crate::v2::render::success(tool, &serde_json::json!({"results": composed.results}), meta, &text)
                    .map_err(jsonrpc_internal)?;
                if let Some(envelope_meta) = rendered["structuredContent"]["meta"].as_object_mut() {
                    envelope_meta.insert("composed".to_owned(), composed.meta);
                }
                Ok(rendered)
            }
            Err(V2PreciseRecallFailure::Invalid(error)) => Ok(recall_argument_refusal(tool, error, meta)),
            Err(V2PreciseRecallFailure::Unavailable) => Ok(recall_unavailable_refusal(tool, meta)),
        };
    }
    let result = match request.operation {
        V2RecallLensOperation::RecallPrecise => crate::v2::recall_lens::execute_precise_recall_under(&coordinator, &registry.default.handle, &request, now_millis, explicit_ceiling).map(|data| crate::v2::recall_lens::V2RecipeRecallData { results: data.results, metadata: data.capabilities }),
        V2RecallLensOperation::RecallTemporal => crate::v2::recall_lens::execute_temporal_recall(&coordinator, &registry.default.handle, &request, now_millis),
        V2RecallLensOperation::RecallConnected => crate::v2::recall_lens::execute_connected_recall(&coordinator, &registry.default.handle, &request, now_millis),
        V2RecallLensOperation::RecallScoped => crate::v2::recall_lens::execute_scoped_recall(&coordinator, &registry.default.handle, &request, now_millis),
        V2RecallLensOperation::RecallShaped => crate::v2::recall_lens::execute_shaped_recall(&coordinator, &registry.default.handle, &request, now_millis),
        V2RecallLensOperation::RecallDistilled => crate::v2::recall_lens::execute_distilled_recall(&coordinator, &registry.default.handle, &request, now_millis, &reference_expansion_limits),
        V2RecallLensOperation::RecallVague => crate::v2::recall_lens::execute_vague_recall(&coordinator, &registry.default.handle, &request),
        V2RecallLensOperation::RecallWalk => crate::v2::recall_lens::execute_walk_recall(&coordinator, &registry.default.handle, &request, now_millis),
        _ => return Err(JSONRPCError::new(JSONRPCErrorCode::INTERNAL_ERROR, "unsupported selected recall operation")),
    };
    match result {
        Ok(data) => {
            // Labels are wire text. The opt-in query line precedes distilled
            // recall's savings display; no other recall carries distillation.
            let label = match request.operation {
                V2RecallLensOperation::RecallConnected => "connected recall",
                V2RecallLensOperation::RecallScoped => "scoped recall",
                V2RecallLensOperation::RecallShaped => "shaped recall",
                V2RecallLensOperation::RecallDistilled => "distilled recall",
                V2RecallLensOperation::RecallTemporal => "temporal recall",
                V2RecallLensOperation::RecallWalk => "walk recall",
                V2RecallLensOperation::RecallVague => "vague recall",
                V2RecallLensOperation::RecallPrecise => "precise recall",
                // Unreachable: the match above returns an internal error for
                // every operation outside these eight. The arm exists only to
                // make the match exhaustive over the lens variants.
                _ => "typed recall",
            };
            let mut text = format!("Returned {} {} result(s).", data.results.len(), label);
            if matches!(request.operation, V2RecallLensOperation::RecallDistilled | V2RecallLensOperation::RecallVague | V2RecallLensOperation::RecallWalk)
                && matches!(request.values.get("echo_query"), Some(crate::v2::recall_lens::V2RecallLensValue::Bool(true)))
            {
                if let Some(crate::v2::recall_lens::V2RecallLensValue::String(query)) = request.values.get("query") {
                    let searched = if request.operation == V2RecallLensOperation::RecallVague { query.trim() } else { query.as_str() };
                    let line = searched.replace("\r\n", " ").replace('\r', " ").replace('\n', " ");
                    text.push_str("\nquery: ");
                    text.push_str(&line);
                }
            }
            if let Some(display) = data.metadata.as_ref().and_then(|capabilities| capabilities["distillation"]["display"].as_str()) {
                text.push('\n');
                text.push_str(display);
            }
            crate::v2::render::success(tool, &data, meta, &text).map_err(jsonrpc_internal)
        }
        Err(V2PreciseRecallFailure::Invalid(error)) => Ok(recall_argument_refusal(tool, error, meta)),
        Err(V2PreciseRecallFailure::Unavailable) => Ok(recall_unavailable_refusal(tool, meta)),
    }
}
