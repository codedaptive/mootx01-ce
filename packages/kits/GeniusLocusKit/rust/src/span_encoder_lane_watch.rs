//! A span encoder bound to its estate's lane: it refuses to encode once the
//! lane is dead, and turns the lane off on a lane-fatal error before the
//! error reaches the caller, so the lane is already off when the caller sees
//! it. Twin of Swift `SpanEncoderLaneWatch`.

use std::ops::Deref;
use std::sync::Arc;

use corpus_kit::encoder::{ComputePlacement, EncoderError, EncoderModelSpec, SpanEncoder};

use crate::span_encoder_lane_cause::span_encoder_lane_cause;
use crate::span_encoder_lane_fault::is_lane_fatal;
use crate::span_encoder_lane_state::SpanEncoderLaneState;

/// Wraps `base` for one lane. An `encode_query` or `encode_spans` first reads
/// the lane: a dead lane fails with `EncoderError::ModelDead(cause)`, with no
/// call to `base`. Otherwise the call goes to `base`; a lane-fatal error it
/// returns turns the lane off with the cause `encode <variant> (<text>)`,
/// then is returned; any other error is returned as is. `spec` and
/// `compute_placement` are `base`'s. `base` is any pointer to an encoder: an
/// `Arc` for an encoder the coordinator hands out, a reference for one a
/// caller supplies for one call (`run_span_encode_batch_with`).
pub(crate) struct SpanEncoderLaneWatch<B> {
    pub(crate) base: B,
    pub(crate) lane: Arc<SpanEncoderLaneState>,
}

impl<B: Deref> SpanEncoderLaneWatch<B>
where
    B::Target: SpanEncoder,
{
    fn watched<T>(&self, call: impl FnOnce() -> Result<T, EncoderError>) -> Result<T, EncoderError> {
        if let Some(cause) = self.lane.dead_cause() {
            return Err(EncoderError::ModelDead(cause));
        }
        call().inspect_err(|error| {
            if is_lane_fatal(error) {
                self.lane.turn_off(self.base.spec(), span_encoder_lane_cause("encode", error));
            }
        })
    }
}

impl<B: Deref + Send + Sync> SpanEncoder for SpanEncoderLaneWatch<B>
where
    B::Target: SpanEncoder,
{
    fn spec(&self) -> &EncoderModelSpec {
        self.base.spec()
    }

    fn encode_query(&self, text: &str) -> Result<Vec<f32>, EncoderError> {
        self.watched(|| self.base.encode_query(text))
    }

    fn encode_spans(&self, spans: &[&str]) -> Result<Vec<Vec<f32>>, EncoderError> {
        self.watched(|| self.base.encode_spans(spans))
    }

    fn compute_placement(&self) -> Option<ComputePlacement> {
        self.base.compute_placement()
    }
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicUsize, Ordering};

    use super::*;

    struct Failing(EncoderModelSpec, Option<EncoderError>, AtomicUsize);

    impl SpanEncoder for Failing {
        fn spec(&self) -> &EncoderModelSpec {
            &self.0
        }
        fn encode_query(&self, _text: &str) -> Result<Vec<f32>, EncoderError> {
            self.2.fetch_add(1, Ordering::SeqCst);
            self.1.clone().map_or(Ok(vec![1.0]), Err)
        }
        fn encode_spans(&self, spans: &[&str]) -> Result<Vec<Vec<f32>>, EncoderError> {
            self.encode_query("").map(|v| vec![v; spans.len()])
        }
    }

    #[test]
    fn span_encoder_lane_watch_turns_the_lane_off_on_a_lane_fatal_error_only() {
        // (error from the base, lane cause after one encode, the second encode's result, base calls)
        let rows: [(Option<EncoderError>, Option<&str>, Result<Vec<f32>, EncoderError>, usize); 4] = [
            (None, None, Ok(vec![1.0]), 2),
            (Some(EncoderError::InferenceFailed("i".into())), None, Err(EncoderError::InferenceFailed("i".into())), 2),
            (
                Some(EncoderError::ModelDead("x".into())),
                Some("encode model dead (x)"),
                Err(EncoderError::ModelDead("encode model dead (x)".into())),
                1,
            ),
            (
                Some(EncoderError::DeadlineExceeded("run 10 s".into())),
                Some("encode deadline exceeded (run 10 s)"),
                Err(EncoderError::ModelDead("encode deadline exceeded (run 10 s)".into())),
                1,
            ),
        ];
        for (error, cause, second, calls) in rows {
            let base = Arc::new(Failing(EncoderModelSpec::floor(), error.clone(), AtomicUsize::new(0)));
            let lane = Arc::new(SpanEncoderLaneState::new(&[1; 16]));
            let watch = SpanEncoderLaneWatch { base: base.clone(), lane: Arc::clone(&lane) };
            assert_eq!(watch.encode_spans(&["a"]).err(), error, "the first encode returns the base's error");
            assert_eq!(lane.dead_cause().as_deref(), cause, "{error:?}");
            assert_eq!(watch.encode_query("q"), second, "{error:?}");
            assert_eq!(base.2.load(Ordering::SeqCst), calls, "{error:?}");
        }
    }
}
