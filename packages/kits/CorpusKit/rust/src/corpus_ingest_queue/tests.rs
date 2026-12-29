// tests.rs: the corpus_ingest_queue unit tests, one file per behaviour in `tests/`, sharing
// `tests/support.rs`.

use super::*;
use queuekit::StreamId;
use substrate_types::hlc::HLC;

mod support;

mod await_ingest_drain_observes;
mod drop_while_standing_by;
mod ingest_job;
mod on_encoded_ordering;
mod refusal_healing;
mod refused_at_the_top;
mod transient_retry;
