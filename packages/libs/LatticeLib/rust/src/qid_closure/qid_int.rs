// qid_closure/qid_int.rs — qid_int, the integer part of a Q-ID.

/// The integer part of a Q-ID ("Q146" → 146). Returns 0 when the value has
/// no parseable trailing integer or is empty — 0 is the null Q-ID at the
/// SubstrateML lattice-anchor boundary.
pub fn qid_int(qid: &str) -> u64 {
    let digits: String = qid.chars().skip_while(|c| !c.is_ascii_digit()).collect();
    digits.parse::<u64>().unwrap_or(0)
}
