use super::*;

/// The adjective bitmap of a fact holding `fact` once its source holds
/// `source`: the fact's own bits, with the source's access fields.
pub fn regraded(fact: i64, source: i64) -> i64 {
    (fact & !ACCESS_MASK) | (source & ACCESS_MASK)
}
