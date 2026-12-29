// float_lane.rs: the whole-record float query surface of `Corpus`.
//
// Holds the observable `FloatLaneOutcome`, the per-query `FloatDiscriminationSignal`, and the
// nearest / farthest per-signal recall over the stored float rows (vector_index 1). The module is
// always compiled; with no float rows or no float-capable provider the queries return an
// `Unavailable*` outcome.

mod discrimination_signal_from_outcome;
mod float_discrimination_signal;
mod float_farthest_per_signal;
mod float_lane_outcome;
mod float_nearest;
mod float_nearest_for_slot;
mod float_nearest_per_signal;
mod float_nearest_per_signal_with_discrimination;

pub(crate) use discrimination_signal_from_outcome::discrimination_signal_from_outcome;
pub use float_discrimination_signal::FloatDiscriminationSignal;
pub use float_lane_outcome::FloatLaneOutcome;
