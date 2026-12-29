// WindowLevel.swift
//
// Part of hierarchical temporal compression; the overview is in TemporalCompression.swift.

import Foundation
import SubstrateTypes

public enum WindowLevel: Int, Comparable, Sendable {
    case hour    = 0
    case day     = 1
    case week    = 2
    case month   = 3
    case quarter = 4
    case year    = 5

    public static func < (lhs: WindowLevel, rhs: WindowLevel) -> Bool {
        return lhs.rawValue < rhs.rawValue
    }

    /// Next coarser level, or nil if already at year (the coarsest).
    public var nextCoarser: WindowLevel? {
        return WindowLevel(rawValue: rawValue + 1)
    }

    /// Approximate seconds in one window of this level.
    public var approxSeconds: Int64 {
        switch self {
        case .hour:    return 3600
        case .day:     return 86_400
        case .week:    return 604_800
        case .month:   return 2_592_000
        case .quarter: return 7_776_000
        case .year:    return 31_536_000
        }
    }
}
