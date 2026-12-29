import Foundation

/// Plan the consumption of one page fetched `ORDER BY item_id` with `limit`.
///
/// A page cut by the limit can end inside an item with several vectors
/// (multi-vector models). Rows within one item arrive in no particular order,
/// so the cut rows cannot be told apart from the missing ones: the last
/// item's rows are discarded and re-read from the start of the next page. An
/// item with more rows than a page would then never advance, which
/// `FloatScanPageEnd.readItemWhole` resolves.
///
/// Items are compared byte for byte (UTF-8), the way the storage layer's
/// `item_id` predicates and `ORDER BY` compare them. Swift's `==` on `String`
/// treats canonically equivalent spellings as equal, which would let two
/// distinct stored items read as one here.
internal func planFloatScanPage(itemIDs: [String], limit: Int) -> FloatScanPagePlan {
    if itemIDs.count < limit || itemIDs.isEmpty {
        return FloatScanPagePlan(completeRows: itemIDs.count, end: .done)
    }
    let last = itemIDs[itemIDs.count - 1]
    var position = itemIDs.count - 1
    while position > 0 {
        position -= 1
        if !itemIDs[position].utf8.elementsEqual(last.utf8) {
            return FloatScanPagePlan(completeRows: position + 1, end: .resumeAtItem)
        }
    }
    return FloatScanPagePlan(completeRows: 0, end: .readItemWhole)
}
