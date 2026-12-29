// 256-bit epistemic fingerprint per cookbook § 3.1.
//
// The fingerprint is the substrate's universal coordinate system
// for STRUCTURAL similarity, distinct from the lattice anchor
// (which is the universal coordinate system for TOPIC similarity).
// Hamming distance over fingerprints is the cognition tier's
// primary structural-similarity primitive.
//
// Four 64-bit blocks, each a SimHash over a different aspect of
// the row:
//
//   block0 (bits 0..64)    Bitmap-LSH      § 3.2
//   block1 (bits 64..128)  Lattice-LSH     § 3.3
//   block2 (bits 128..192) Lineage+Temp    § 3.4
//   block3 (bits 192..256) Channel+Source  § 3.5
//
// Hamming distance over the full fingerprint is the sum of
// per-block Hamming distances. Per-block distance answers a more
// targeted similarity question (e.g. "same topic neighborhood"
// independent of temporal block).
//
// I-17 (cross-noun fingerprint compatibility): every noun type
// produces fingerprints in this same four-block structure under
// the same per-block hyperplane families. Missing fields fill
// with a deterministic null sub-hash so Hamming distance remains
// well-defined across pairs of noun types.

mod fingerprint256;
mod fingerprint256_impl;
mod fingerprint256_combinators_impl;
mod fingerprint256_error;
mod display_for_fingerprint256_error;
mod error_for_fingerprint256_error;

// Batch variants: for ML inference and retrieval, vectorize across rows
// rather than across blocks.
mod zip4_batch;
mod map4_batch;

pub use fingerprint256::Fingerprint256;
pub use fingerprint256_error::Fingerprint256Error;
pub use map4_batch::map4_batch;
pub use zip4_batch::zip4_batch;

// Test vectors (cookbook § 18.2). Illustrative only. The canonical
// fingerprint vectors are Tier 1 primitives gated by the shared
// cross-language conformance harness (SUBSTRATETYPES_SPEC § 7); this
// module's tests do not execute that harness.

#[cfg(test)]
mod tests;
