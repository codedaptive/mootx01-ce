//! `retention_ceiling_second_floor`: the ISO-8601 floor of the clamp's ceiling second.

use super::epoch_to_iso8601::{epoch_to_iso8601, MAX_EPOCH_SECS};

/// Floor of the ceiling second that retention always removes, including valid times
/// in that second and clamped out-of-range inputs such as epoch milliseconds passed
/// as seconds. The cutoff arm alone can leave these rows behind. Match the whole
/// second, not one string: Swift writes .999 for upper-out-of-range input, while
/// Rust retains the input fraction when it clamps.
pub(super) fn retention_ceiling_second_floor() -> String {
    epoch_to_iso8601(MAX_EPOCH_SECS as f64)
}
