// EstateCoordinator::release_idle_cross_encoders: returns idle loaded scorers to the idle lane state.

use crate::coordinator::EstateCoordinator;

use super::uuid_text::uuid_text;
use super::CrossEncoderLane;

impl EstateCoordinator {
    /// Release every loaded cross encoder that has had no rerank for the idle
    /// time at `now_millis`; its lane returns to idle and the next rerank
    /// loads it again. Runs at the start of every recall (the coordinator is
    /// single-threaded, so a release never overlaps a rerank in progress) and
    /// may be called by a host tick. A scorer a host registered is never released.
    pub fn release_idle_cross_encoders(&self, now_millis: i64) {
        let idle = self.cross_encoder_timings.get().idle_unload_millis;
        let mut slots = self.pair_scorers.borrow_mut();
        for (handle, lane) in slots.iter_mut() {
            let CrossEncoderLane::Resident { directory: Some(directory), last_used_millis, .. } = lane else {
                continue;
            };
            if now_millis.saturating_sub(*last_used_millis) < idle {
                continue;
            }
            eprintln!(
                "mootx01 cross encoder: estate {} released after {} s idle; the next rerank loads it again",
                uuid_text(handle),
                idle / 1000
            );
            let directory = directory.clone();
            *lane = CrossEncoderLane::Idle { directory };
        }
    }
}
