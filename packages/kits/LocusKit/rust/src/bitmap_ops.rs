//! §2.8 packed-layout field-extraction helpers.
//!
//! Substrate math primitives live in the substrate crates, not here. At i64
//! bitmap width, `substrate_kernel::bit_field` holds `masked_equals`
//! (`(bitmap & mask) == expected`, the test [`and_mask`] also evaluates),
//! `extract_field`, `popcount`, `hamming_distance` and `xor_fold`. At canonical
//! Fingerprint256 width, Hamming distance is `substrate_types::hamming` and
//! OR-reduce is `substrate_types::or_reduce`; `substrate_kernel::kernel`
//! dispatches `hamming_distance_256` and `or_reduce_256` across its scalar and
//! SIMD kernels.
//! The functions of this module are LocusKit-domain
//! field reads on a SINGLE row's packed-layout bitmap (cookbook §2.8
//! verification table; spec §7.7's "field equality" / "cluster membership" /
//! "field value" cases). They are NOT cross-row aggregates and NOT
//! cross-bitmap comparisons; those route through `substrate_types` and `substrate_kernel`.
//!
//! When a per-column bit op needs a substrate_types or substrate_kernel primitive, pack
//! the i64 column into block 0 of a Fingerprint256 via
//! [`crate::fingerprint256_adapters::fingerprint_from_column`] and
//! unpack via [`crate::fingerprint256_adapters::column_from_fingerprint`].
//!
//! Every function is marked `#[inline]` so the evaluator's hot path
//! compiles to a single instruction sequence per row with no call
//! overhead.

use substrate_kernel::bit_field;

mod and_mask;
mod shift_extract;
mod threshold_compare;
mod threshold_op;

pub use and_mask::and_mask;
pub use shift_extract::shift_extract;
pub use threshold_compare::threshold_compare;
pub use threshold_op::ThresholdOp;

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests;
