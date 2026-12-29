// float_lane.rs: the whole-record dense float surface of `CorpusContentEngine`.
//
// The per-signal nearest and farthest recall the RecallDirector whole-record
// lane consumes, the discrimination signal, `recompose_dense_vector`, and the
// forced-error test seams.

use super::*;

mod emit_engine_metric;
mod recompose_dense;
mod per_signal_queries;
mod per_signal_similarity;
mod stored_float_matches;
mod float_nearest;
mod float_per_signal;
mod float_test_seams;
