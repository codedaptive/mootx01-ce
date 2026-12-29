// compareBytes.swift
//
// A comparison helper of the dataset sort order (datasetSortCompare.swift).

import Foundation

func compareBytes<A: Sequence, B: Sequence>(_ x: A, _ y: B) -> Int
where A.Element == UInt8, B.Element == UInt8 {
    var xi = x.makeIterator()
    var yi = y.makeIterator()
    while true {
        switch (xi.next(), yi.next()) {
        case (nil, nil): return 0
        case (nil, _): return -1
        case (_, nil): return 1
        case (let bx?, let by?) where bx != by: return bx < by ? -1 : 1
        default: continue
        }
    }
}
