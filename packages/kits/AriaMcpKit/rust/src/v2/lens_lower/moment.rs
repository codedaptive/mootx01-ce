//! `CoordinatorRecallLensLower::moment`: the moment lens.

use cognition_kit::run_moment;

use serving_lib::JsonValue;
use crate::v2::recall_lens::{V2RecallLensAdmission, V2RecallLensError, V2RecallLensRequest, V2RecallLensResult};
use super::{call_event_window, CoordinatorRecallLensLower, MAXIMUM_WINDOW_MILLIS, parse_iso8601_millis, required_string, result, row, usize_value};

impl CoordinatorRecallLensLower {
    pub(super) fn moment(
        &self,
        admission: &V2RecallLensAdmission,
        request: &V2RecallLensRequest,
    ) -> Result<V2RecallLensResult, V2RecallLensError> {
        // The v2 grammar carries comparison_windows as an opaque string with no
        // typed window-array decoder, so only the empty-comparison form is admitted here.
        if request.values.contains_key("comparison_windows") {
            return Err(V2RecallLensError::Unavailable);
        }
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
        let coordinator = self.coordinator.lock().map_err(|_| ())?;
        let output = run_moment(
            &coordinator,
            &admission.estate_handle,
            (start, end),
            &[],
            admission.now_millis,
        )
        .map_err(|_| ())?;
        let ranking = output
            .result
            .ranking
            .into_iter()
            .map(|rank| {
                Ok(JsonValue::Object(row([(
                    "hamming_distance",
                    usize_value(rank.hamming_distance as usize)?,
                )])))
            })
            .collect::<Result<Vec<_>, V2RecallLensError>>()?;
        Ok(result(
            request.operation,
            vec![row([
                ("window_count", usize_value(output.window_count)?),
                ("ranking", JsonValue::Array(ranking)),
            ])],
        ))
    }
}
