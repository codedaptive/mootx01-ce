//! Scalar float-vector operations for the substrate kernel layer.
//!
//! These are the canonical IEEE-754 scalar implementations of L2 norm,
//! L2 normalisation, dot product, and cosine similarity. Every backend
//! that needs these operations MUST produce bit-identical output to this
//! scalar reference — no BLAS, no platform intrinsics; the scalar path
//! is the reference the conformance gate measures against.
//!
//! Placement rationale: SUBSTRATEKERNEL_SPEC §5.8 makes this scalar path
//! the canonical reference that consumers must match bit for bit, with no
//! hardware intrinsics and no BLAS. Float-vector ops belong in
//! substrate-kernel alongside the PortableKernel trait, HammingNN, and
//! SimHash. Higher crates (corpus-kit-providers, locus-kit,
//! genius-locus-kit) MUST use these ops rather than reimplement them inline.
//!
//! ## Numeric contract (bit-identity specification)
//!
//! `l2_norm(v)`:
//!   normSq = 0.0f32; for x in v: normSq += x*x; return normSq.sqrt()
//!   — Single IEEE-754 add-then-accumulate loop; no fused operations.
//!
//! `l2_normalize(v)`:
//!   norm_sq = sum of x*x over v (same scalar loop as l2_norm but keeps
//!             the squared form to avoid two sqrt calls)
//!   if norm_sq <= 0: return v unchanged (zero-vector passthrough)
//!   inv_norm = 1.0 / norm_sq.sqrt()   — spelled out, see NOTE below
//!   multiply each element by inv_norm in-place
//!
//!   The zero-vector contract: a zero input returns the zero vector
//!   unchanged. This is intentional — an all-zero context sum is an
//!   honest "no information" signal.
//!
//!   NOTE on .recip() vs 1.0/sqrt: Rust defines `.recip()` as `1.0 / self`,
//!   so `norm_sq.sqrt().recip()` and `1.0 / norm_sq.sqrt()` are the same
//!   operation. The code spells out `1.0 / sqrt` so the operation sequence
//!   reads exactly as the numeric contract above. The unit test
//!   `l2_normalize_bit_pattern_matches_operation_order` pins one bit pattern.
//!
//! `dot(a, b)`:
//!   sum = 0.0f32; for (x, y) in zip(a, b): sum += x*y; return sum
//!   Precondition: a.len() == b.len(). A mismatch panics in every build.
//!
//! `cosine(a, b)`:
//!   Defined ONLY for L2-normalised inputs (norm ≈ 1.0). For unit
//!   vectors, cosine similarity equals the dot product.

// MARK: - Euclidean norm

mod l2_norm;
pub use l2_norm::l2_norm;

// MARK: - L2 normalisation

mod l2_normalize;
pub use l2_normalize::l2_normalize;

// MARK: - Dot product

mod dot;
pub use dot::dot;

// MARK: - Cosine similarity (unit-vector inputs)

mod cosine;
pub use cosine::cosine;

// MARK: - Unit tests

#[cfg(test)]
mod tests;
