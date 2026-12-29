use genius_locus_kit::branches::BranchId;

/// The distinct ids in `ids`, sorted by the id's text (the lowercase hyphenated form that
/// `Display` prints). Refusals and outcomes both follow this order.
pub(super) fn sorted_distinct_ids(ids: &[BranchId]) -> Vec<BranchId> {
    let mut sorted = ids.to_vec();
    sorted.sort_by_key(|bid| bid.to_string());
    sorted.dedup();
    sorted
}
