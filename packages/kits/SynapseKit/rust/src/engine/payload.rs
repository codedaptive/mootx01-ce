//! VectorPayload — typed vector envelope.
//!
//! The kind tag selects the
//! interpretation of the raw bytes:
//!
//! - Binary (0): 32-byte Engram wire form — 4 × u64 LE. Bit 0 is the LSB
//!   of the first block, matching the Engram encoding documented in the
//!   retrieval algorithms reference §0.
//! - Float32 (1): `dim` × f32 LE, 4 bytes per element.
//! - Int8 (2): `dim` × i8, one byte per element, scaled by `scale`. The
//!   symmetric per-vector quantisation policy (substrate-kernel `int8_vec`:
//!   scale = max|v|/127,
//!   q = round-half-away(v/scale) clamped to ±127, similarity =
//!   Σ u·q × scale). Int8 rows are written by
//!   `VectorStore::write_span_vectors` (one row per encoder span,
//!   `vector_index` = span index) and read back by `span_vectors`; they
//!   never enter the resident Hamming array or a float index. The
//!   quantisation policy is SYNAPSEKIT_SPEC §I-4a; the span-row layout
//!   (`item_id`, `vector_index`, `ext`) is §I-4b.
//!
//! The binary payload is exactly the Engram wire form so that
//! `VectorPayload { kind: VectorKind::Binary, .. }` is zero-meaning-loss
//! inter-convertible with the existing Engram path.

use engram_lib::Engram;
use crate::error::SynapseKitError;
mod vector_kind;
mod vector_payload;
#[cfg(test)]
mod tests;

pub use vector_kind::VectorKind;
pub use vector_payload::VectorPayload;
