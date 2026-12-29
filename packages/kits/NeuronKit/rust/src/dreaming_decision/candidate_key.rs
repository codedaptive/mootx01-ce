// dreaming_decision/candidate_key.rs
//
// The `candidate_key` function.

/// Canonical, order-independent key for an endpoint pair, so A<->B and
/// B<->A collapse to one candidate.
pub fn candidate_key(a: &str, b: &str) -> String {
    if a <= b {
        format!("{a}|{b}")
    } else {
        format!("{b}|{a}")
    }
}
