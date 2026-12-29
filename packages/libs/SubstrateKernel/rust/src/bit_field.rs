// bit_field.rs
//
// Parametric bit-field primitives for the substrate's packed-row
// bitmap encoding. Per cookbook §1.4 (I-25), every substrate atomic lives
// in one library and is consumed by name: every kit-level bit operation
// routes through this module. Kits do NOT open-code
// `(bitmap >> shift) & mask` or `(bitmap & !mask) | (value << shift)`.
// They call `bit_field::extract_field(...)` and
// `bit_field::write_field(...)`.
//
// Rationale:
//
//   1. Centralization — when the cookbook bit-layout spec changes,
//      one library changes, every kit follows. M1 (SubstrateLib owns
//      substrate math) in its full strength.
//
//   2. Portability — the substrate is the one hard port. Once
//      SubstrateLib's conformance tests pass on a new platform,
//      every kit works on that platform without per-kit re-verification.
//
//   3. SIMD readiness — bulk operations over packed-row bitmaps
//      want to live in one kernel (cookbook §4.4 / I-19).
//
// All operations are pure functions over i64 values; `xor_fold` takes
// any iterator of i64. No allocation, no side effects, predictable cost.
//
// Bounds: shift in [0, 64), width in [1, 64], shift + width <= 64.
// Violations trigger `panic!` with a message naming the offending
// parameters — bit-position bugs surface immediately at the call
// site rather than silently corrupting adjacent fields.

// MARK: - Field extract/write

mod extract_field;
mod write_field;
pub use extract_field::extract_field;
pub use write_field::write_field;

// MARK: - Masked equality

mod masked_equals;
pub use masked_equals::masked_equals;

// MARK: - Flag extract/write

mod extract_flag;
mod write_flag;
pub use extract_flag::extract_flag;
pub use write_flag::write_flag;

// MARK: - Bulk-friendly atomics

mod hamming_distance;
mod popcount;
mod xor_fold;
pub use hamming_distance::hamming_distance;
pub use popcount::popcount;
pub use xor_fold::xor_fold;

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests;
