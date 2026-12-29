// RecallCrossScope.swift
//
// Part of the PLAN stage of the union-best recall; RecallFetchPlan.swift's
// header gives what the plan decides and why.

import Foundation
import LocusKit
import SynapseKit

/// How much of the pool the cross column scores. Ordered so a union takes
/// the wider scope.
enum RecallCrossScope: Int, Sendable, Comparable {
    /// The column is not scored and no pair classifier loads.
    case off = 0
    /// The manifest (or profile) pool and head (`CrossEncoderLimits`).
    case budgetSlice = 1
    /// Every pool row up to `CrossEncoderLimits.poolCeiling` (developer log).
    case wholePool = 2

    static func < (a: RecallCrossScope, b: RecallCrossScope) -> Bool { a.rawValue < b.rawValue }
}
