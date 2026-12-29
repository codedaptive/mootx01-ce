// `RestartScope`: what a restart of a source's inference at byte zero keeps.

/// What a restart at byte zero keeps besides the lease, which every restart
/// keeps so it never takes another worker's lease.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum RestartScope {
    /// New work: other content, recipe, content kind or extraction mode, or a
    /// completed source run again. The partial-pass bound, backoff, first-owed
    /// time and refusal count belong to the work they were earned on (the
    /// partial-pass bound holds until the source or recipe changes), so they
    /// start over.
    NewWork,
    /// The same work started again (an access change, a refusal, a
    /// qualification or template-library change, a filtered-negative re-run):
    /// the partial-pass bound, backoff, first-owed time and refusal count carry
    /// over.
    SameWork,
}
