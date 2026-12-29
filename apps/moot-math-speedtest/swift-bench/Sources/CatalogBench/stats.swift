// CatalogBench/stats.swift
//
// Minimum, mean and standard deviation of a timing sample set.

import Foundation

func stats(_ samples: [UInt64]) -> (UInt64, UInt64, UInt64) {
    let minimum = samples.min() ?? 0
    let meanDouble = samples.reduce(0.0) { $0 + Double($1) } / Double(max(samples.count, 1))
    let variance = samples.reduce(0.0) { $0 + pow(Double($1) - meanDouble, 2) }
        / Double(max(samples.count, 1))
    return (minimum, UInt64(meanDouble.rounded()), UInt64(sqrt(variance).rounded()))
}
