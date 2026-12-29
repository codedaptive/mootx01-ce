use std::collections::BTreeMap;

use genius_locus_kit::EstateHandle;
use locus_kit::filter::RecallFrame;
use locus_kit::provenance::Sensitivity;
use serde_json::json;

use crate::v2::codec::V2InvalidArgument;

use super::recipe_row::recipe_row;
use super::{
    scoped_filter, V2ComposedRecallData, V2PreciseRecallFailure,
    V2RecallLensOperation, V2RecallLensRequest, V2RecallLensValue,
};

/// moot_recall_composed — CognitionKit `run_composed_recall` over the selected
/// v2 surface. The filter is the recall default lifecycle and the call's
/// start_date / end_date window, narrowed to `wing`; `end_date` (floored to
/// the epoch second) is the as-of instant a `time_window` threshold measures
/// from. Chain anchors are walked as given: the tunnel read matches either
/// UUID spelling against the one the estate stored. Rows: one per
/// returned member body, each with its unit index, `retrievalSource`
/// `composed`, the unit's score columns and the unit's `replacedBy`.
pub fn execute_composed_recall(
    coordinator: &genius_locus_kit::EstateCoordinator,
    handle: &EstateHandle,
    request: &V2RecallLensRequest,
    now_millis: i64,
) -> Result<V2ComposedRecallData, V2PreciseRecallFailure> {
    use genius_locus_kit::composed_recall_operators::UnitThreshold;
    if request.operation != V2RecallLensOperation::RecallComposed {
        return Err(V2PreciseRecallFailure::Unavailable);
    }
    let decoded = match request.values.get("composed") {
        Some(V2RecallLensValue::Composed(config)) => (**config).clone(),
        _ => return Err(V2PreciseRecallFailure::Unavailable),
    };
    let filter = scoped_filter(request)?;
    let window = crate::v2::event_window::window().map_err(|e| {
        V2PreciseRecallFailure::Invalid(V2InvalidArgument::new(format!("$.{}", e.path), e.message))
    })?;
    let as_of = window.and_then(|w| w.end_millis).map(|millis| millis.div_euclid(1000));
    if as_of.is_none() && decoded.select.thresholds.iter().any(|op| matches!(op, UnitThreshold::TimeWindow { .. })) {
        return Err(V2PreciseRecallFailure::Invalid(V2InvalidArgument::new(
            "$.select.thresholds",
            "Argument 'select.thresholds' holds a time_window threshold, which measures from end_date; pass end_date.",
        )));
    }
    // The recipe refuses a configuration it cannot run before its first read;
    // the estate is resolved after it, for the row metadata read below.
    let composed_request = cognition_kit::composed_recall::ComposedRecallRequest {
        config: decoded,
        filter: filter.clone(),
        as_of,
    };
    let result = match crate::recipe_tools::execute_composed_recall_typed(coordinator, handle, &composed_request, now_millis) {
        Ok(result) => result,
        Err(cognition_kit::RecipeRunError::Recipe(cognition_kit::RecipeError::InvalidConfiguration { parameter, reason })) => {
            return Err(V2PreciseRecallFailure::Invalid(V2InvalidArgument::new(format!("$.{parameter}"), reason)));
        }
        Err(_) => return Err(V2PreciseRecallFailure::Unavailable),
    };
    crate::v2::report_withheld::record(result.withheld);

    // Row metadata from a body-free read under the same filter; the body is
    // the one the recipe hydrated, within the unit's budget.
    let member_ids: Vec<String> = result
        .units
        .iter()
        .flat_map(|unit| unit.bodies.iter().map(|body| body.id.clone()))
        .collect();
    let mut frame = RecallFrame::new(vec![filter]);
    frame.hydration_level = locus_kit::filter::HydrationLevel::Structured;
    let estate = coordinator.estate_for(handle).map_err(|_| V2PreciseRecallFailure::Unavailable)?;
    let admitted = estate
        .get_drawers_matching_frame(&member_ids, &frame)
        .map_err(|_| V2PreciseRecallFailure::Unavailable)?
        .admissible;
    let by_id: BTreeMap<&str, &locus_kit::drawer::Drawer> =
        admitted.iter().map(|drawer| (drawer.id.as_str(), drawer)).collect();
    let mut results = Vec::new();
    let mut cut = Vec::new();
    for (unit_index, unit_body) in result.units.iter().enumerate() {
        let unit = &unit_body.unit;
        for body in &unit_body.bodies {
            let Some(drawer) = by_id.get(body.id.as_str()) else { continue };
            let room = unit.members.iter().find(|member| member.id == body.id).map(|member| member.room.clone());
            let mut row = recipe_row(drawer, room, None, Some("composed".to_owned()), None);
            let object = row.as_object_mut().expect("structured recall row is an object");
            // The verbatim body, only when the fail-closed decode of the
            // provenance is Normal or Elevated; a restricted or secret row
            // (an undeclared raw decodes to secret) keeps its marker subject
            // and no body.
            object.remove("bestSpan");
            if matches!(
                Sensitivity::from_provenance_fail_closed(drawer.provenance),
                Sensitivity::Normal | Sensitivity::Elevated
            ) && !body.content.is_empty() {
                object.insert("bestSpan".to_owned(), json!(body.content));
            }
            object.insert("unit".to_owned(), json!(unit_index));
            object.insert("scores".to_owned(), json!(unit.scores));
            if let Some(replaced_by) = unit.replaced_by {
                object.insert("replacedBy".to_owned(), json!(replaced_by));
            }
            results.push(row);
        }
        if let Some(cut_id) = &unit_body.cut_member_id {
            cut.push(json!({"unit": unit_index, "id": cut_id}));
        }
    }
    let trace = result.trace;
    let meta = json!({
        "gathered": trace.gathered,
        "bounded": trace.bounded,
        "units": trace.units,
        "afterThreshold": trace.after_threshold,
        "picked": trace.picked,
        "absentSignals": result.absent_signals.iter().map(|signal| signal.name()).collect::<Vec<_>>(),
        "cut": cut,
    });
    Ok(V2ComposedRecallData { results, meta })
}
