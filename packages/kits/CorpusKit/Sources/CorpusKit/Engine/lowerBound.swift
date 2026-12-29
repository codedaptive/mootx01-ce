// lowerBound.swift
//
// Binary search shared by `PostingCursor` and the inverted index's cursor order.

/// First index in `low..<count` whose element satisfies
/// `isAtOrPast`, or `count` when none does. `isAtOrPast` must be monotone over
/// the range (false… then true…), which holds for any `>= target` test over an
/// ascending array. Binary search: O(log(count - low)).
func lowerBound(from low: Int, count: Int, where isAtOrPast: (Int) -> Bool) -> Int {
    var lo = low
    var hi = count
    while lo < hi {
        let mid = lo + (hi - lo) / 2
        if isAtOrPast(mid) { hi = mid } else { lo = mid + 1 }
    }
    return lo
}
