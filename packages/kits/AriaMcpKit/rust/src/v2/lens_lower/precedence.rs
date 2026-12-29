//! `CoordinatorRecallLensLower::precedence`: the precedence lens.

use cognition_kit::run_precedence;
use genius_locus_kit::{bridge_audit_event, event_lag_pairs};
use locus_kit::adjectives::AdjectiveSensitivity;
use substrate_ml::temporal_causality_fold::TemporalFieldCoord;

use serving_lib::JsonValue;
use crate::v2::recall_lens::{V2RecallLensAdmission, V2RecallLensError, V2RecallLensRequest, V2RecallLensResult};
use super::{call_event_window, CoordinatorRecallLensLower, MAXIMUM_WINDOW_MILLIS, parse_iso8601_millis, required_string, result, row, usize_value};

impl CoordinatorRecallLensLower {
    pub(super) fn precedence(
        &self,
        admission: &V2RecallLensAdmission,
        request: &V2RecallLensRequest,
    ) -> Result<V2RecallLensResult, V2RecallLensError> {
        let start = parse_iso8601_millis(required_string(request, "windowStart")?).ok_or(())?;
        let end = parse_iso8601_millis(required_string(request, "windowEnd")?).ok_or(())?;
        if start > end {
            return Err(V2RecallLensError::Unavailable);
        }
        // The call's start_date / end_date window narrows
        // the lens's own window to their overlap; no overlap is a refusal, not
        // an empty scan.
        let (start, end) = match call_event_window()? {
            Some(window) => window.intersect(start, end).ok_or(V2RecallLensError::Unavailable)?,
            None => (start, end),
        };
        // A window spanning decades scans the entire corpus and exhausts
        // memory, so the window is capped at three years.
        if end.saturating_sub(start) > MAXIMUM_WINDOW_MILLIS {
            return Err(V2RecallLensError::Unavailable);
        }
        let target = TemporalFieldCoord::new(
            required_string(request, "targetField")?,
            required_string(request, "targetValue")?,
        );
        let coordinator = self.coordinator.lock().map_err(|_| ())?;
        let eligible_row_ids = coordinator
            .all_drawers_bounded(&admission.estate_handle, None)
            .map_err(|_| ())?
            .into_iter()
            .filter(|drawer| {
                drawer.event_time >= start
                    && drawer.event_time <= end
                    && !matches!(
                        drawer.adjective_sensitivity(),
                        AdjectiveSensitivity::Restricted | AdjectiveSensitivity::Secret
                    )
            })
            .filter_map(|drawer| {
                uuid::Uuid::parse_str(&drawer.id)
                    .ok()
                    .map(|id| id.as_u128())
            })
            .collect::<std::collections::HashSet<_>>();
        let entries = coordinator
            .audit_events(&admission.estate_handle, None, 50_000)
            .map_err(|_| ())?
            .iter()
            .filter(|event| eligible_row_ids.contains(&event.row_id.0))
            .flat_map(bridge_audit_event)
            .collect::<Vec<_>>();
        let temporal_entries = event_lag_pairs(&entries, start, end);
        let output = run_precedence(&temporal_entries, &target, 5, 128);
        let antecedents = output
            .antecedents
            .into_iter()
            .map(|antecedent| {
                Ok(JsonValue::Object(row([
                    (
                        "source",
                        JsonValue::Object(row([
                            ("fieldPath", JsonValue::String(antecedent.source.field_path)),
                            ("valueRepr", JsonValue::String(antecedent.source.value_repr)),
                        ])),
                    ),
                    (
                        "lag_bucket",
                        JsonValue::Integer(i64::from(antecedent.lag_bucket)),
                    ),
                    ("count", JsonValue::Integer(antecedent.count)),
                ])))
            })
            .collect::<Result<Vec<_>, V2RecallLensError>>()?;
        Ok(result(
            request.operation,
            vec![row([
                ("entry_count", usize_value(output.entry_count)?),
                ("antecedents", JsonValue::Array(antecedents)),
            ])],
        ))
    }
}
