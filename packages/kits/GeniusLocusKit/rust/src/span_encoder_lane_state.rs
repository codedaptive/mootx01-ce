//! The span-encoder lane of one estate for one open: live, or dead with the
//! dead model's spec and the cause. Shared between the coordinator and the
//! `SpanEncoderLaneWatch` around every encoder it hands out, since a watch
//! cannot call back into the coordinator. A reopen gets a new state, so a late
//! error from a watch of an earlier open never turns a later open's lane off.
//! The state also records the watches `watched_span_encoder` makes for the
//! lane, so those are never wrapped again; the one-call watch
//! `run_span_encode_batch_with` makes over a borrowed encoder is not recorded.
//!
//! A watch only records the death; the coordinator's teardown (drop the bulk
//! lanes' encoder, bump the recall generation) runs at its next read of the
//! lane, once (`settle`).

use std::sync::{Arc, Mutex, MutexGuard, PoisonError, Weak};

use corpus_kit::encoder::{EncoderModelSpec, SpanEncoder};

use crate::brain::span_encode_duty::SpanEncodeFailing;
use crate::dead_span_encoder_lane::DeadSpanEncoderLane;

struct DeadLane {
    spec: EncoderModelSpec,
    cause: String,
    settled: bool,
}

pub(crate) struct SpanEncoderLaneState {
    /// The estate's UUID text, for the lane-off line.
    estate: String,
    dead: Mutex<Option<DeadLane>>,
    /// The watches handed out for this lane, held weakly so a dropped watch
    /// is not kept alive.
    watches: Mutex<Vec<Weak<dyn SpanEncoder>>>,
    failing: Mutex<Option<SpanEncodeFailing>>,
}

impl SpanEncoderLaneState {
    pub(crate) fn new(estate_uuid: &[u8; 16]) -> Self {
        SpanEncoderLaneState { estate: uuid::Uuid::from_bytes(*estate_uuid).to_string(), dead: Mutex::new(None), watches: Mutex::new(Vec::new()), failing: Mutex::new(None) }
    }

    fn lock(&self) -> MutexGuard<'_, Option<DeadLane>> {
        self.dead.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn lock_watches(&self) -> MutexGuard<'_, Vec<Weak<dyn SpanEncoder>>> {
        self.watches.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Record `watch` as a watch of this lane, first dropping the entries
    /// whose watch is gone so the list stays bounded.
    pub(crate) fn record_watch(&self, watch: &Arc<dyn SpanEncoder>) {
        let mut watches = self.lock_watches();
        watches.retain(|weak| weak.strong_count() > 0);
        watches.push(Arc::downgrade(watch));
    }

    /// True when `encoder` is a watch recorded for this lane. Comparing data
    /// addresses is sound: a held `Weak` keeps its allocation reserved, so no
    /// other encoder can sit at a recorded address.
    pub(crate) fn is_watch(&self, encoder: &dyn SpanEncoder) -> bool {
        self.lock_watches().iter().any(|weak| std::ptr::addr_eq(weak.as_ptr(), std::ptr::from_ref(encoder)))
    }

    pub(crate) fn record_failing(&self, failing: Option<SpanEncodeFailing>) {
        *self.failing.lock().unwrap_or_else(PoisonError::into_inner) = failing;
    }

    pub(crate) fn failing(&self) -> Option<SpanEncodeFailing> {
        *self.failing.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// The cause the lane went off with, or `None` while it is live.
    pub(crate) fn dead_cause(&self) -> Option<String> {
        self.lock().as_ref().map(|dead| dead.cause.clone())
    }

    /// The marker standing for the dead model, or `None` while the lane is live.
    pub(crate) fn dead_marker(&self) -> Option<DeadSpanEncoderLane> {
        self.lock().as_ref().map(|dead| DeadSpanEncoderLane { spec: dead.spec.clone(), cause: dead.cause.clone() })
    }

    /// Turn the lane off for `spec` with `cause`, writing the one lane-off
    /// line. Only the first cause counts: returns false, and writes nothing,
    /// when the lane is already off.
    pub(crate) fn turn_off(&self, spec: &EncoderModelSpec, cause: String) -> bool {
        let mut dead = self.lock();
        if dead.is_some() {
            return false;
        }
        eprintln!(
            "mootx01 encoder: estate {} {} lane off, {cause}; recall runs lexical-only until the estate reopens",
            self.estate, spec.model_id
        );
        *dead = Some(DeadLane { spec: spec.clone(), cause, settled: false });
        true
    }

    /// True once, for the first call after the lane went off: the caller then
    /// runs the coordinator's teardown. False while live and on every later call.
    pub(crate) fn settle(&self) -> bool {
        match self.lock().as_mut() {
            Some(dead) if !dead.settled => {
                dead.settled = true;
                true
            }
            _ => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn span_encoder_lane_state_keeps_the_first_cause_and_settles_once() {
        let lane = SpanEncoderLaneState::new(&[7; 16]);
        let spec = EncoderModelSpec::floor();
        assert_eq!((lane.dead_cause(), lane.settle()), (None, false), "live");
        assert!(lane.dead_marker().is_none());
        assert!(lane.turn_off(&spec, "encode model dead (x)".into()));
        assert!(!lane.turn_off(&spec, "encode deadline exceeded (y)".into()), "a later cause is ignored");
        assert_eq!(lane.dead_cause().as_deref(), Some("encode model dead (x)"));
        let marker = lane.dead_marker().expect("marker");
        assert_eq!((marker.spec, marker.cause.as_str()), (spec, "encode model dead (x)"));
        assert!(lane.settle(), "the first read after death settles");
        assert!(!lane.settle(), "and only the first");
    }
}
