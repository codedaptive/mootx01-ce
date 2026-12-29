use super::*;

/// The adjective bitmap a fact is filed with when it carries `sent` and its
/// source holds `held` on this device, and the two came from different places:
/// an arriving fact under a held source (the arrival rule), or facts that
/// arrived before their drawer when the drawer lands. Each access field takes
/// the stricter side, compared by decoded rank, never raw integer: the higher
/// [`sensitivity_rank`] (written as its canonical raw); public only when both
/// sides are public, else private (0); and the held trust, this device's
/// current grade of the source. Trust does not gate export or sync, but default
/// recall filters on it (`Trustworthy`). Every other bit is `sent`'s. It never yields secret and public
/// together from two sides that are each not: the seam refuses a sent value
/// that is ([`readable_adjective`]), and a gate-admitted drawer never is.
pub fn arrived(sent: i64, held: i64) -> i64 {
    let put = |bits: i64, shift: i64, value: i64| (bits & !(63 << shift)) | (value << shift);
    let filed = put(sent, 6, SENSITIVITY_TIERS[sensitivity_rank(sent).max(sensitivity_rank(held))]);
    let filed = put(filed, 12, if is_public(sent) && is_public(held) { 32 } else { 0 });
    put(filed, 18, (held >> 18) & 63)
}
