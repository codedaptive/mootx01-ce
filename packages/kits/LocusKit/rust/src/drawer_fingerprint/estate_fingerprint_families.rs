use substrate_types::hyperplane::HyperplaneFamily;

// MARK: - Estate fingerprint families

/// The four hyperplane families for one estate, derived from its UUID.
/// Built once and held; generation is a one-time per-estate cost.
///
/// The families come from `HyperplaneFamily::block_families`, the same
/// canonical routine the shared pairing families use, so the local and
/// shared constructions cannot drift: per-block diversified seeds and
/// the canonical widths `[192, 64, 64, 64]`. Only the base seed differs
/// — the estate UUID here versus the pairing nonce there.
///
/// Density is `1.0`. The Rust signature has no default, so the constructor
/// passes `1.0` explicitly, and cross-port fingerprints match only at that density.
pub struct EstateFingerprintFamilies {
    pub families: [HyperplaneFamily; 4],
    pub estate_uuid: String,
}
