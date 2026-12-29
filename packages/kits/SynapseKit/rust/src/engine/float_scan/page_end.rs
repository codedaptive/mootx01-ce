//! `PageEnd`: what follows a page in a keyset-paged scan.

/// What follows a page in a keyset-paged scan.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PageEnd {
    /// The page held fewer rows than its limit: the table is exhausted and
    /// every row of the page is complete.
    Done,
    /// The page was full. Its last item may have rows past the limit, so the
    /// item is left out of this page's complete rows and the next page starts
    /// at that item (`item_id >=`).
    ResumeAtItem,
    /// The page was full and every row belongs to one item, so no item on it
    /// is known to be complete. The caller reads that item whole with an
    /// unpaged query, then continues after it (`item_id >`).
    ReadItemWhole,
}
