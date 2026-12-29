//! The span-encode batch function `mootx01 upgrade` runs (ENCODER_RERANK
//! CONTRACT §10, §12): for every drawer whose bit 27 (`SPAN_INDEXED`) is
//! clear, cut the content into spans, encode them with the ACTIVE registry
//! model, quantise to int8, write the span rows, set the bit. This is the
//! same per-batch sequence the resident's REM-ALPHA `spanEncode` duty
//! (`brain::span_encode_duty`) performs on a live estate; the upgrade runs
//! it here over a CLOSED estate's storage, after the maintenance open has
//! finished, so no coordinator or daemon has to be alive for the backfill.
//!
//! Contract names this helper codes against:
//!   - corpus-kit `EncoderModelSpec`, `SpanEncoder::encode_spans`,
//!     `encoder::spanner::{words, spans}` (§7);
//!   - corpus-kit-providers `SpanEncoderFactory::make_with_batch(spec, model_dir, batch, threads, unit)`,
//!     `model_dir_for(model_id, data_dir) -> Option<PathBuf>` (§7, bundling).
//!
//! The seed row is constructed through
//! `EstateCoordinator::seed_default_encoder_model_in` (seeding belongs to
//! provision and serve; the upgrade backfill is one of the
//! two authorised seeders, alongside the GLK activation path at open). This
//! keeps the one construction site for the seed row.
//!
//! Failure contract (§7): no active row, a missing model directory, a vocab
//! hash mismatch, or a load failure is a clean skip: recall stays
//! lexical-only, the caller prints one line, nothing is written.
//!
//! Index: the report, the batch size, the backfill and its per-drawer step
//! live beside it in `span_encode_backfill/`.

// The pieces name the upgrade step's error as `super::upgrade::StepCause`;
// this import is what `super::upgrade` resolves to from inside them.
use super::upgrade;

mod batch_size;
mod encode_drawer;
mod run;
mod span_encode_report;

pub(crate) use batch_size::BATCH_SIZE;
pub(crate) use run::run;
pub(crate) use span_encode_report::SpanEncodeReport;

#[cfg(test)]
mod shared_store_tests;
