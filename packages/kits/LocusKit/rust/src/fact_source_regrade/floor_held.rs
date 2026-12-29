use super::*;

/// Whether a fact's floor stopped a relaxation: on some access field `merged`
/// (the merge's result) is laxer than `prior` (the fact before the write), and
/// `floored` (the merge raised to the floor) keeps that field stricter than
/// `merged`. The re-grade counts these facts ([`Outcome::held_up`];
/// LOCUSKIT_SPEC § FACT_SOURCE_REGRADE, Count).
pub fn floor_held(prior: i64, merged: i64, floored: i64) -> bool {
    let trust = |bits: i64| (bits >> 18) & 63;
    (sensitivity_rank(merged) < sensitivity_rank(prior) && sensitivity_rank(floored) > sensitivity_rank(merged))
        || (is_public(merged) && !is_public(prior) && !is_public(floored))
        || (trust(merged) < trust(prior) && trust(floored) > trust(merged))
}
