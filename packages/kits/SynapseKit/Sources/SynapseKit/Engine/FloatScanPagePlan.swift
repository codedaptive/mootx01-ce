import Foundation

/// How a fetched page is consumed: which leading rows are complete, and what
/// the next page is.
internal struct FloatScanPagePlan: Equatable {
    /// The first `completeRows` rows of the page belong to items whose rows
    /// are all on the page; score exactly these.
    let completeRows: Int
    /// What to do after scoring them.
    let end: FloatScanPageEnd
}
