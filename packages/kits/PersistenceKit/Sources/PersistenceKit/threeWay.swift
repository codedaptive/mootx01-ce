// threeWay.swift
//
// A comparison helper of the dataset sort order (datasetSortCompare.swift).

import Foundation

func threeWay<T: Comparable>(_ x: T, _ y: T) -> Int {
    x == y ? 0 : (x < y ? -1 : 1)
}
