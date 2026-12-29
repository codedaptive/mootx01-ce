/// The decoded strictness rank of a sensitivity field (bits 6-11): normal 0,
/// elevated 1, restricted 2, secret 3 (raws 0/16/32/48). A raw outside the four
/// tiers ranks as secret, the strictest: a merge must never read an unknown
/// value as laxer than it may be.
pub fn sensitivity_rank(adjective: i64) -> usize {
    match (adjective >> 6) & 63 { 0 => 0, 16 => 1, 32 => 2, _ => 3 }
}
