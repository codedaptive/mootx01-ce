use super::*;

/// The filed-access floor of a fact holding `operational` and `adjective`, as
/// adjective access fields (bits 6-23, every other bit clear), each field
/// without a floor at its laxest value: the recorded floor
/// ([`KGFact::access_floor_of`]) when bit 17 is set; otherwise the fields where
/// the fact is stricter than `source` ([`stricter_fields`]), the source's
/// adjective the comparison is made against (the source before the write being
/// applied when that is known, else the source row now; no write has moved an
/// unrecorded fact's access since filing, so these are the fields it was filed
/// stricter than its source); with no source (`None`), the fact's own access
/// fields, every field floored (fail-safe). Never secret and public together
/// ([`without_i22`]).
pub fn floor(operational: i64, adjective: i64, source: Option<i64>) -> i64 {
    if let Some(recorded) = KGFact::access_floor_of(operational) { return without_i22(recorded); }
    match source {
        None => without_i22(adjective & ACCESS_MASK),
        Some(source) => without_i22(stricter_fields(adjective, source)),
    }
}
