use genius_locus_kit::branches::BranchStatus;

/// The lowercase status name used in refusal texts: `active`, `won`, `merged` or
/// `discarded`. This matches the Swift `BranchStatus` raw values. GLK's `BranchStatus`
/// derives only `Debug`, which would print `Won`, so the names are written out here.
pub(super) fn branch_status_name(status: BranchStatus) -> &'static str {
    match status {
        BranchStatus::Active => "active",
        BranchStatus::Won => "won",
        BranchStatus::Merged => "merged",
        BranchStatus::Discarded => "discarded",
    }
}
