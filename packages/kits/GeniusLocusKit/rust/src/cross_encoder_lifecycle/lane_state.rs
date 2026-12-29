// EstateCoordinator: the lifecycle's timing values and the lane state a handle reports.

use crate::coordinator::EstateCoordinator;
use crate::EstateHandle;

use super::{CrossEncoderLane, CrossEncoderLaneState, CrossEncoderTimings};

impl EstateCoordinator {
    /// Replace the lifecycle's timing values (tests pass shorter ones; the
    /// product keeps the named constants).
    #[cfg(any(test, feature = "test-seams"))]
    pub fn set_cross_encoder_timings(&self, timings: CrossEncoderTimings) {
        self.cross_encoder_timings.set(timings);
    }

    /// The lane state of `handle`'s cross encoder, or `None` when no check
    /// has run (or the build cannot load one).
    pub fn cross_encoder_lane_state(&self, handle: &EstateHandle) -> Option<CrossEncoderLaneState> {
        self.pair_scorers.borrow().get(handle).map(|lane| match lane {
            #[cfg(feature = "cross-encoder")]
            CrossEncoderLane::Off { .. } => CrossEncoderLaneState::Off,
            CrossEncoderLane::Idle { .. } | CrossEncoderLane::Resident { .. } => CrossEncoderLaneState::On,
            #[cfg(feature = "cross-encoder")]
            CrossEncoderLane::Retrying { .. } =>CrossEncoderLaneState::TemporarilyUnavailable,
        })
    }
}
