use crate::fact_source_regrade::{unfileable_access, without_i22, SENSITIVITY_TIERS, TRUST_VALUES};

/// The declared bitmap for `bits`, every other bit unchanged:
/// - a sensitivity field off the four tiers maps up to the next stricter tier
///   (1-15 to 16, 17-31 to 32, 33-47 to 48), and a raw above secret (49-63) to
///   secret, the strictest tier;
/// - a trust field above ambient (7-63) maps to ambient (6), the least trusted
///   declared raw;
/// - when that makes the row secret and public together, its exportability
///   becomes private (I-22, [`without_i22`]), the stricter value;
/// - a row that is secret and public together, with every value declared, is
///   written private too: every peer's seam refuses it, so it would never sync
///   again either.
///
/// The same rule holds for drawers, facts and tunnels (LOCUSKIT_SPEC §
/// FACT_SOURCE_REGRADE, Upgrade).
/// Each mapped field only tightens. A bitmap whose values are all declared and
/// that is not secret and public is returned unchanged, so a second run writes
/// nothing.
pub fn declared(bits: i64) -> i64 {
    if unfileable_access(bits).is_none() { return bits; }
    let sensitivity = (bits >> 6) & 63;
    let tier = SENSITIVITY_TIERS.iter().copied().find(|tier| *tier >= sensitivity).unwrap_or(48);
    let mut out = (bits & !(63 << 6)) | (tier << 6);
    if !TRUST_VALUES.contains(&((out >> 18) & 63)) {
        out = (out & !(63 << 18)) | (*TRUST_VALUES.end() << 18);
    }
    without_i22(out)
}
