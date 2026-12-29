// mutation_kind.rs: the named mutation operations of `mutate`.

/// Named mutation operations for `mutate`. This boundary carries no
/// exportability correction: LocusKit's `MutationKind::CorrectExportability`
/// is reached through `locus_kit::Estate` and the ARIA `correct_exportability`
/// path, so the coordinator never dispatches one from here. `CorrectSensitivity`
/// and `CorrectTrust` carry raw i64 values to stay independent of the locus_kit
/// adjective enum types; the coordinator maps them to the LocusKit
/// `MutationKind` enum at the dispatch boundary.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MutationKind {
    Confirm,
    Reject,
    Contest,
    Resolve,
    Supersede,
    Revive,
    Accept,
    /// Carries a raw sensitivity value; the numeric domain is the
    /// scale-gapped layout 0/16/32/48 (normal=0, elevated=16,
    /// restricted=32, secret=48).
    CorrectSensitivity(i64),
    /// Carries a raw trust value; the domain is 0..=6 (verbatim 0 to ambient 6).
    CorrectTrust(i64),
}
