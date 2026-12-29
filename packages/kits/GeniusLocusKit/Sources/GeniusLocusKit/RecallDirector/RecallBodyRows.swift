// RecallBodyRows.swift
//
// Part of the PLAN stage of the union-best recall; RecallFetchPlan.swift's
// header gives what the plan decides and why.

import Foundation
import LocusKit
import SynapseKit

/// The rows whose body the fetch reads.
struct RecallBodyRows: OptionSet, Sendable, Hashable {
    let rawValue: Int
    /// Rows whose lane score ties another row's in the same lane list: the
    /// content tie-break needs their content (and no other row's).
    static let tieRows = RecallBodyRows(rawValue: 1 << 0)
    /// The rows the cross column scores (the classifier reads their text).
    static let crossRows = RecallBodyRows(rawValue: 1 << 1)
    /// Every admissible pool row, for the MMR's shingle similarity (a
    /// `.full` frame only; other levels run the MMR on the source-mask proxy).
    static let mmrRows = RecallBodyRows(rawValue: 1 << 2)
    /// The returned rows (`.full` and `.structured` frames).
    static let returnedRows = RecallBodyRows(rawValue: 1 << 3)
}
