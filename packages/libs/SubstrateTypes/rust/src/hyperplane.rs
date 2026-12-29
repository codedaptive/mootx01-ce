// 64 pseudo-random hyperplanes per fingerprint block, generated
// deterministically from a 32-byte seed the caller supplies. Four
// families total (H_0..H_3), one per block of the 256-bit
// fingerprint, each from a per-block seed that block_families derives
// from the caller's base seed.
//
// Each hyperplane is a ±1-valued vector of the appropriate length
// (192 for block 0, 64 for blocks 1..3). For binary inputs, the
// dot product reduces to:
//
//   sign(<v, h>) = sign(popcount(v & h.positive) - popcount(v & h.negative))
//
// CONSTITUTIONAL: the base seed behind an estate's families must not
// change within that estate version. `generate` takes the seed from
// its caller. LocusKit derives an estate's base seed from the
// uppercase, hyphenated estate UUID, so the seed is fixed along with
// the estate (LOCUSKIT_SPEC B-7c). Rotation requires a new estate or
// a v2 successor architecture migration. This is what makes
// fingerprints stable across captures and what allows cross-replica
// sync (CRDT § 5) to converge.

mod hyperplane;
mod hyperplane_impl;
#[cfg(feature = "serde-support")]
mod hyperplane_raw;
#[cfg(feature = "serde-support")]
mod try_from_hyperplane_raw_for_hyperplane;
mod hyperplane_family;
mod hyperplane_family_impl;
#[cfg(feature = "serde-support")]
mod hyperplane_family_raw;
#[cfg(feature = "serde-support")]
mod try_from_hyperplane_family_raw_for_hyperplane_family;
mod split_mix64;

pub use hyperplane::Hyperplane;
pub use hyperplane_family::HyperplaneFamily;

// Estate seed ownership
//
// This module does not know which estate it serves. The base seed is
// supplied by the caller, and the families are a pure function of it
// and of the density the caller passes to block_families (the block
// widths are fixed). LocusKit derives each estate's base seed from the
// uppercase, hyphenated estate UUID and passes it to block_families, so
// the same UUID rebuilds the same four families in memory with density
// 1.0, the value LocusKit passes (LOCUSKIT_SPEC B-7c). The families
// are not stored in the estate manifest. The derivation uses no user
// entropy and no secure PRNG.
//
// In memory, the block 0 planes span 192 input bits and the block 1
// to 3 planes span 64. A Hyperplane holds positive and negative
// masks.
//
// Federation extends with H_shared_household, H_shared_fleet,
// H_shared_company, H_shared_industry, H_shared_msp — same
// generation, different seeds per pairing scope.

#[cfg(test)]
mod tests;
