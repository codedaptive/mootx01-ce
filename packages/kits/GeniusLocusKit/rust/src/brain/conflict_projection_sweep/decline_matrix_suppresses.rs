// `decline_matrix_suppresses`: the decline matrix's suppression decision for
// one candidate filing.

/// The decline matrix's suppression decision for one candidate filing.
/// Pure — unit-tested directly for every direction of the tier
/// ordering (tier1 > tier2 > tier3).
///
/// Rules:
/// - a rejection at a HIGHER tier class (numerically lower) than the
///   filing suppresses regardless of label — the rejected proof damns
///   the maybe;
/// - a rejection at the SAME tier suppresses only when its label equals
///   the renewal identity or starts with that identity followed by a space
///   (F14; version bumps renew per F15);
/// - a rejection at a LOWER tier class never suppresses;
/// - a record with an unknown (`None`) tier never suppresses.
pub fn decline_matrix_suppresses(
    filing_tier: u8,
    renewal_identity: &str,
    withdrawn_records: &[(Option<u8>, String)],
) -> bool {
    withdrawn_records.iter().any(|(tier, label)| {
        let Some(tier) = tier else {
            return false;
        };
        *tier < filing_tier
            || (*tier == filing_tier
                && (label == renewal_identity
                    || label.starts_with(&format!("{renewal_identity} "))))
    })
}
