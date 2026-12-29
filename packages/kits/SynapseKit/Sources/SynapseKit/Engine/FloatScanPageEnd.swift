import Foundation

/// What follows a page in a keyset-paged scan.
internal enum FloatScanPageEnd: Equatable {
    /// The page held fewer rows than its limit: the table is exhausted and
    /// every row of the page is complete.
    case done
    /// The page was full. Its last item may have rows past the limit, so the
    /// item is left out of this page's complete rows and the next page starts
    /// at that item (`item_id >=`).
    case resumeAtItem
    /// The page was full and every row belongs to one item, so no item on it
    /// is known to be complete. The caller reads that item whole with an
    /// unpaged query, then continues after it (`item_id >`).
    case readItemWhole
}
