use super::*;

/// The access fields a floor read against the source at filing (`filing`)
/// clears from the floor read against the source today (`today`): each field
/// `today` holds off its laxest value ([`LAXEST_ACCESS`]) and `filing` holds at
/// it, by name, in field order: `sensitivity` (bits 6-11), `exportability`
/// (12-17), `trust` (18-23). Both are floors as the repair writes them
/// ([`stricter_fields`] then [`without_i22`]), so the names match the floor
/// written. A field `filing` floors and `today` does not is added, not cleared,
/// and is not named.
pub fn trail_cleared_fields(today: i64, filing: i64) -> Vec<&'static str> {
    [("sensitivity", 6), ("exportability", 12), ("trust", 18)]
        .into_iter()
        .filter(|&(_, shift)| {
            let field = |bits: i64| (bits >> shift) & 63;
            field(today) != field(LAXEST_ACCESS) && field(filing) == field(LAXEST_ACCESS)
        })
        .map(|(name, _)| name)
        .collect()
}
