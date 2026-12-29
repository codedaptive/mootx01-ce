//! The call's start_date / end_date window for a lens.

use crate::v2::codec::V2InvalidArgument;
use crate::v2::recall_lens::V2RecallLensError;

/// The call's start_date / end_date window, validated by the runner.
/// Its failure is a tool refusal, not a decoder diagnostic.
pub(super) fn call_event_window() -> Result<Option<crate::v2::event_window::EventWindow>, V2RecallLensError> {
    crate::v2::event_window::window().map_err(|e| V2RecallLensError::InvalidArgument(
        V2InvalidArgument::new(e.path, e.message),
    ))
}
