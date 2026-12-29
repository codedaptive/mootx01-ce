//! `CoordinatorRecallLensLower::selected_recall_shaped`: one stored lane through ShapedRecall.

use std::collections::BTreeMap;

use serving_lib::{json_value_from_serde_total, JsonValue};
use crate::v2::{codec::V2InvalidArgument, recall_lens::{V2RecallLensAdmission, V2RecallLensError, V2RecallLensRequest, V2RecallLensResult, V2RecallLensValue}};
use super::{CoordinatorRecallLensLower, optional_string, required_string, result, row};

impl CoordinatorRecallLensLower {
    /// Query one stored lane through ShapedRecall, preserving the admission's
    /// authorization before candidate selection and at source projection.
    pub(super) fn selected_recall_shaped(
        &self,
        admission: &V2RecallLensAdmission,
        request: &V2RecallLensRequest,
    ) -> Result<V2RecallLensResult, V2RecallLensError> {
        use genius_locus_kit::signal_read::SignalReadRequest;
        use locus_kit::{filter::{Filter, HydrationLevel}, provenance::Sensitivity};

        let invalid = |path: &str, message: &str| V2RecallLensError::InvalidArgument(
            V2InvalidArgument::new(path, message),
        );
        let signal = request.selected_signal().ok_or(V2RecallLensError::Unavailable)?;
        if request.values.contains_key("preset") {
            return Err(invalid("$.preset", "An explicit signal cannot accompany a preset."));
        }
        if optional_string(request, "mode")? != Some("only") {
            return Err(invalid("$.mode", "An explicit signal requires mode 'only'."));
        }
        let query = required_string(request, "query")?;
        if query.trim().is_empty() {
            return Err(invalid("$.query", "An explicit signal requires a nonempty query."));
        }
        let bound = |key: &str| -> Result<Option<usize>, V2RecallLensError> {
            match request.values.get(key) {
                None => Ok(None),
                Some(V2RecallLensValue::Integer(value)) if (1..=256).contains(value) => Ok(Some(*value)),
                // The decode check's wording: each bound by name.
                _ => Err(invalid(&format!("$.{key}"), &format!("A selected signal's {} must be at most 256.",
                    if key == "frontier_k" { "candidate budget" } else { "result limit" }))),
            }
        };
        let limit = bound("limit")?.unwrap_or(20).min(50);
        let budget = bound("frontier_k")?;
        let scoped = super::super::recall_lens::scoped_filter(request).map_err(|error| match error {
            super::super::recall_lens::V2PreciseRecallFailure::Invalid(error) => V2RecallLensError::InvalidArgument(error),
            super::super::recall_lens::V2PreciseRecallFailure::Unavailable => V2RecallLensError::Unavailable,
        })?;
        let mut filter_chain = admission.authorization_frame.filter_chain.clone();
        filter_chain.push(scoped);
        let filter = Filter::All(filter_chain.clone());
        let coordinator = self.coordinator.lock().map_err(|_| ())?;
        let output = cognition_kit::shaped_recall::run_signal(
            &coordinator, &admission.estate_handle,
            SignalReadRequest {
                query: query.to_owned(), signal: signal.clone(), mode: "only".to_owned(),
                filter, limit, budget,
            },
            admission.now_millis, &std::collections::HashMap::new(),
        ).map_err(|_| ())?;
        let selected = output.selected_signal_result.ok_or(V2RecallLensError::Unavailable)?;
        if selected.result_kind != "sources" {
            let mut items = Vec::new();
            for item in &selected.items {
                if selected.result_kind == "terms" {
                    items.push(serde_json::json!({"id":item.id,"term":item.content,"wingID":item.room,"score":item.score}));
                    continue;
                }
                let Some(container) = &item.container else { continue; };
                if selected.result_kind != "containers" { continue; }
                let members = item.topic.as_ref().map(|topic| topic.member_source_ids.clone())
                    .unwrap_or_else(|| container.representative_sources.iter().map(|source| source.id.clone()).collect());
                let mut frame = admission.authorization_frame.clone();
                frame.filter_chain = filter_chain.clone(); frame.hydration_level = HydrationLevel::Full;
                frame.limit = None; frame.trace_limit = None;
                let drawers = coordinator.estate_for(&admission.estate_handle).map_err(|_| ())?
                    .get_drawers_matching_frame(&members, &frame).map_err(|_| ())?.admissible;
                let visible: BTreeMap<_, _> = drawers.iter().filter(|drawer|
                    matches!(Sensitivity::from_provenance_fail_closed(drawer.provenance), Sensitivity::Normal | Sensitivity::Elevated)
                    && !drawer.content.is_empty()).map(|drawer| (drawer.id.as_str(), drawer)).collect();
                if members.iter().any(|id| !visible.contains_key(id.as_str())) { continue; }
                let evidence: Vec<_> = container.representative_sources.iter().filter_map(|source| {
                    let drawer = visible.get(source.id.as_str())?;
                    let mut row = super::super::recall_lens::v2_candidate_from_drawer(drawer);
                    row.score = Some(source.score);
                    let mut projected = crate::result_composer::structured_row_object(&row);
                    // Evidence carries the admitted verbatim body (gated by
                    // `visible` above), not the composer's first-sentence preview.
                    projected["bestSpan"] = serde_json::Value::String(drawer.content.clone());
                    Some(projected)
                }).collect();
                if evidence.is_empty() { continue; }
                let mut row = serde_json::json!({"id":item.id,"label":item.content,"scopeID":item.room,
                    "score":item.score,"evidence":evidence});
                if let Some(topic) = &item.topic { row["topic"] = serde_json::to_value(topic).map_err(|_| ())?; }
                items.push(row);
            }
            let mut row = BTreeMap::new();
            row.insert("resultKind".into(), JsonValue::String(selected.result_kind));
            row.insert("items".into(), json_value_from_serde_total(serde_json::Value::Array(items)));
            row.insert("readReceipt".into(), json_value_from_serde_total(serde_json::to_value(selected.read_receipt).map_err(|_| ())?));
            return Ok(V2RecallLensResult { operation: request.operation, rows: vec![row] });
        }
        let ids = selected.items.iter().map(|item| item.id.clone()).collect::<Vec<_>>();
        let mut frame = admission.authorization_frame.clone();
        frame.filter_chain = filter_chain;
        frame.hydration_level = HydrationLevel::Full;
        frame.limit = None;
        frame.trace_limit = None;
        let drawers = if ids.is_empty() { Vec::new() } else {
            coordinator.estate_for(&admission.estate_handle).map_err(|_| ())?
                .get_drawers_matching_frame(&ids, &frame).map_err(|_| ())?.admissible
        };
        let nodes = coordinator.try_resolve_drawer_node_names(
            &admission.estate_handle,
            &drawers.iter().map(|drawer| drawer.parent_node_id.clone()).collect::<Vec<_>>(),
        ).map_err(|_| ())?;
        let drawers = drawers.into_iter().map(|drawer| (drawer.id.clone(), drawer)).collect::<BTreeMap<_, _>>();
        let items = selected.items.iter().filter_map(|item| {
            let drawer = drawers.get(&item.id)?;
            // The existing v2 projector enforces provenance sensitivity and
            // strips body representations before any source reaches the wire.
            let mut row = super::super::recall_lens::v2_candidate_from_drawer(drawer);
            if matches!(Sensitivity::from_provenance_fail_closed(drawer.provenance), Sensitivity::Normal | Sensitivity::Elevated) {
                // Selected recall omits an absent subject rather than
                // emitting the composer's NO_SUBJECT_MARKER filler.
                row.subject = drawer.subject.clone();
                row.best_span = (!drawer.content.is_empty()).then(|| drawer.content.clone());
            }
            row.score = Some(item.score);
            row.room = nodes.get(&drawer.parent_node_id).map(|(_, room)| room.clone());
            let mut projected = crate::result_composer::structured_row_object(&row);
            // Independent stored-lane queries return complete source evidence.
            // Restore only the body admitted by the provenance gate above;
            // the other recall verbs keep the composer's bounded preview.
            if let Some(body) = row.best_span {
                projected["bestSpan"] = serde_json::Value::String(body);
            }
            Some(projected)
        }).map(json_value_from_serde_total).collect::<Vec<JsonValue>>();
        let receipt = json_value_from_serde_total(serde_json::to_value(&selected.read_receipt).map_err(|_| ())?);
        Ok(result(request.operation, vec![row([
            ("resultKind", JsonValue::String(selected.result_kind)),
            ("items", JsonValue::Array(items)),
            ("readReceipt", receipt),
        ])]))
    }
}
