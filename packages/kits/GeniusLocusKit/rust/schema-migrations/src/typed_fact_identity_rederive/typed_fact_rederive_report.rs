// The counts one typed fact re-derive pass returns.

/// What one pass did. Every acceptance pointer is counted once in `examined`;
/// each one naming a stored retired result lands in exactly one of the other
/// counts.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TypedFactRederiveReport {
    /// Acceptance pointers read.
    pub examined: usize,
    /// Sources whose bit 28 this pass cleared, so they re-derive.
    pub marked: usize,
    /// Retired results whose source already owes extraction (bit 28 clear)
    /// or is settled as rejected (bit 29 set).
    pub already_owed: usize,
    /// Retired results whose source revision already has a pointer under the
    /// current revision, under any spelling of its source id, that names a
    /// stored result.
    pub current: usize,
    /// Retired results that are not complete (an accepted partial
    /// publication), left because the duty would not restart them.
    pub incomplete: usize,
    /// Retired results for a source that is gone, tombstoned, or whose
    /// content or content kind has changed since.
    pub superseded: usize,
}
