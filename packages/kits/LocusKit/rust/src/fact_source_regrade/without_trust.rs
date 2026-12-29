/// `access` with its trust field at its laxest (raw 0). A sender's floor is
/// taken without its trust: the arrival rule files the held source's trust
/// ([`arrived`](super::arrived)), so a peer's floor never pins a fact less trusted than that
/// rule files it (a trust above `Trustworthy` hides it from default recall).
/// LOCUSKIT_SPEC § FACT_SOURCE_REGRADE, Floor (Arrived).
pub fn without_trust(access: i64) -> i64 {
    access & !(63 << 18)
}
