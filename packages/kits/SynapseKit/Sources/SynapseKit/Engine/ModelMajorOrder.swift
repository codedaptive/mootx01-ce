import Foundation

/// Indices `0..<items.count` ordered so that items of one model are adjacent:
/// stable-sorted by model ID in UTF-8 byte order. Items of the same model keep
/// their relative order. Appending a batch in this order opens at most one run
/// per model however the batch interleaves its models.
func modelMajorOrder<T>(_ items: [T], modelID: (T) -> String) -> [Int] {
    var order = Array(items.indices)
    // The index tiebreak makes the order stable whatever the sort's own
    // stability guarantee.
    order.sort { a, b in
        let ma = modelID(items[a])
        let mb = modelID(items[b])
        if modelIDPrecedes(ma, mb) { return true }
        if modelIDPrecedes(mb, ma) { return false }
        return a < b
    }
    return order
}
