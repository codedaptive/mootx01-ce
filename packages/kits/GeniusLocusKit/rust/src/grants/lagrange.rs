// lagrange.rs — LagrangeDecayKey (custody mode 3) and its GF(p) arithmetic.
//
// MARK: - Clean-room provenance (load-bearing legal text — do not edit)
//
// Custody mode 3 is implemented clean-room from the algorithmic description
// in Darwish and Zarras, "Digital Forgetting Using Key Decay," ACM SAC 2023,
// DOI: 10.1145/3555776.3577641, licensed CC BY 4.0.  No code from the
// authors' Python prototype is used or referenced.  The implementation
// derives from the published algorithmic description only.  The activating
// party's `experimental_ip_clearance_confirmed: true` assertion is recorded
// in the grant audit record and is their legal responsibility, not the
// substrate's.  See federation disclosure controls Appendix
// B.3 and B.8.
//
// GF(p) parameters:
//   p = 2^256 − 189   (the largest prime below 2^256)
//   limbs: little-endian [u64; 4], limbs[0] least significant
//   p in limbs: [0xFFFF_FFFF_FFFF_FF43, 0xFF..FF, 0xFF..FF, 0xFF..FF]
//   reduction constant: 2^256 ≡ 189 (mod p)
//   Fermat inverse exponent: p − 2 (limb0 = 0xFFFF_FFFF_FFFF_FF41)
//
// Coefficients and share points are a cross-platform contract: the same
// (seed, threshold, total_shares) must yield the same scope key from
// LagrangeDecayKey::reconstruct on every platform. This is verified in
// tests/grants_parity.rs.

mod decay_field_element;
mod decay_share_point;
mod decay_share_provider;
mod lagrange_decay_key;
mod reference_decay_share_provider;
#[cfg(test)]
mod lagrange_tests;

pub use decay_field_element::DecayFieldElement;
pub use decay_share_point::DecaySharePoint;
pub use decay_share_provider::DecayShareProvider;
pub use lagrange_decay_key::LagrangeDecayKey;
pub use reference_decay_share_provider::ReferenceDecayShareProvider;
