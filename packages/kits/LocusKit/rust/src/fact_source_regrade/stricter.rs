use super::*;

/// The stricter of `fact`'s and `source`'s access on each field, every other
/// bit `fact`'s: the access a demoted accepted fact takes
/// (LOCUSKIT_SPEC § FACT_SOURCE_REGRADE, Scope, Accepted facts).
/// Sensitivity takes the higher decoded rank (written as its canonical raw),
/// exportability is public only when both are, and trust takes the higher raw
/// (less trusted), the order [`tightens`] and the recall filters read, so a raw
/// above ambient (6) is kept as it is. It never widens `fact`: a relaxation the
/// rule withheld from an accepted fact is never delivered by a later tightening
/// of another field. Public only when both sides are, so a secret side never
/// yields public (I-22).
pub fn stricter(fact: i64, source: i64) -> i64 {
    let put = |bits: i64, shift: i64, value: i64| (bits & !(63 << shift)) | (value << shift);
    let out = put(fact, 6, SENSITIVITY_TIERS[sensitivity_rank(fact).max(sensitivity_rank(source))]);
    let out = put(out, 12, if is_public(fact) && is_public(source) { 32 } else { 0 });
    put(out, 18, ((fact >> 18) & 63).max((source >> 18) & 63))
}
