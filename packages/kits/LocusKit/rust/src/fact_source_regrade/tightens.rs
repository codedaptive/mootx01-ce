use super::*;

/// Whether access `after` is stricter than `prior` on at least one field:
/// the decoded sensitivity rank rises ([`sensitivity_rank`]; a raw outside the
/// tiers ranks secret); exportability leaves public (raw 32; any other raw reads
/// private); or the trust raw rises. Trust raws order from verbatim (0) to
/// ambient (6), most to least trusted; the default recall filter
/// (`Trustworthy`, raw below 4) and `TrustAtMost` read that order. A raw above 6
/// is unknown and so ranks as the least trusted. A change can tighten one field
/// and relax another; it still tightens.
pub fn tightens(prior: i64, after: i64) -> bool {
    sensitivity_rank(after) > sensitivity_rank(prior)
        || (is_public(prior) && !is_public(after))
        || (after >> 18) & 63 > (prior >> 18) & 63
}
