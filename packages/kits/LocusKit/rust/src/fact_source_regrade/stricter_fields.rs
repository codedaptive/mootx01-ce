use super::*;

/// The fields where `fact` is strictly stricter than `source`, as access fields
/// (bits 6-23, every other bit clear): each such field holds `fact`'s value
/// (sensitivity as its canonical tier raw), every other field its laxest value
/// ([`LAXEST_ACCESS`]). Strictness reads as [`stricter`] and [`tightens`] do:
/// decoded sensitivity rank, exportability leaving public, trust raw rising.
/// This is the per-field floor (LOCUSKIT_SPEC § FACT_SOURCE_REGRADE, Floor).
pub fn stricter_fields(fact: i64, source: i64) -> i64 {
    let put = |bits: i64, shift: i64, value: i64| (bits & !(63 << shift)) | (value << shift);
    let mut out = LAXEST_ACCESS;
    if sensitivity_rank(fact) > sensitivity_rank(source) {
        out = put(out, 6, SENSITIVITY_TIERS[sensitivity_rank(fact)]);
    }
    if !is_public(fact) && is_public(source) { out = put(out, 12, 0); }
    if (fact >> 18) & 63 > (source >> 18) & 63 { out = put(out, 18, (fact >> 18) & 63); }
    out
}
