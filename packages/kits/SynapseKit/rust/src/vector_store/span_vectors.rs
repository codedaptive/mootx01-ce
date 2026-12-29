//! Encoder span rows in the `vectors` table (ENCODER_RERANK_CONTRACT §3,
//! SYNAPSEKIT_SPEC § I-4b). A retrieval-trained sentence encoder splits each
//! drawer's content into overlapping word windows ("spans"); every span is
//! stored as ONE `vectors` row under the encoder's model id:
//!
//!   item_id       = the drawer UUID
//!   vector_index  = the span index (0-based, span order)
//!   kind          = 2 (Int8), dim = the model dimension
//!   payload       = dim bytes, two's-complement i8 (substrate-kernel int8_vec)
//!   scale         = the per-vector dequantisation scale (REAL)
//!   generation    = the model's serving generation (0 unless a swap happened)
//!   ext           = {"cv":"<content_version>","e":<end_word>,"s":<start_word>}
//!
//! No new table and no new column: this is the multi-vector row shape the
//! table carries (`vector_index`), with the Int8 lane populated under the ratified
//! quantisation policy. Whole-record encoder
//! vectors are never stored — spans only.
//!
//! Why a dedicated API instead of `add_payloads`: a span set is replaced as
//! a unit. Re-encoding a drawer after a content edit must never leave a
//! stale tail (old span 7 surviving next to new spans 0–5), so
//! `write_span_vectors` deletes the item's span rows and inserts the new set
//! in ONE transaction. Span rows never enter the resident Hamming array or a
//! float index: the rerank stage fetches them per query by item id
//! (`span_vectors`) and scores them with `int8_vec::dot_query`; that is the
//! whole read path.
//!
//! `ext` is written by hand with sorted keys and minimal escaping so its bytes
//! are stable across implementations (this crate carries no JSON library).
//! Reading is tolerant of key order.

use super::*;

mod span_vector_write;
mod span_vector_input;
mod span_vector_row;
mod strict_span_vector_malformed_row;
mod strict_span_vector_snapshot;
mod write;
mod read;
mod strict_snapshot;
mod delete;
mod reclaim_retired_vector_rows;
mod span_rows_predicate;
mod validate_span_set;
mod span_ext;
mod span_row_from;
#[cfg(test)]
mod tests;

pub use span_vector_write::SpanVectorWrite;
pub use span_vector_input::SpanVectorInput;
pub use span_vector_row::SpanVectorRow;
pub use strict_span_vector_malformed_row::StrictSpanVectorMalformedRow;
pub use strict_span_vector_snapshot::StrictSpanVectorSnapshot;
use span_rows_predicate::span_rows_predicate;
use validate_span_set::validate_span_set;
pub(crate) use span_ext::{decode_span_ext, encode_span_ext};
use span_row_from::{span_row_from, span_row_index};

/// Upper bound on ids per `IN (...)` clause. SQLite caps expression-tree
/// depth at 1000; 900 leaves headroom for the surrounding predicate.
const SPAN_QUERY_ID_CHUNK: usize = 900;
