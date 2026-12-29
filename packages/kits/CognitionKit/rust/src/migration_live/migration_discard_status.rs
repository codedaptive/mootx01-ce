/// What a by-id promotion or a confirmed discard did for one branch id.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MigrationDiscardStatus {
    /// The branch was `Active` and is now `Discarded`. Its disqualification marker is
    /// cleared.
    Discarded,
    /// The branch was already `Discarded`. Nothing changed.
    AlreadyDiscarded,
    /// The id is the winner of the promotion, so it was not discarded.
    WinnerSkipped,
    /// The coordinator holds no branch with this id.
    Unknown,
    /// A discard was attempted, and the branch did not end up `Discarded`.
    Failed,
}
