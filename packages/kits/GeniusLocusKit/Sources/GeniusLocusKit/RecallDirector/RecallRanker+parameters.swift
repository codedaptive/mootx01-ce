// RecallRanker+parameters.swift — GeniusLocusKit

import Foundation

extension RecallRanker {
    /// Resolve a formula's parameter table: the formula's defaults, then the
    /// manifest's table, then the Shape's, later layers overriding earlier.
    static func parameters(
        for formula: RecallFormula,
        manifest: [String: Float],
        shape: [String: Float]
    ) -> [String: Float] {
        var table = formula.defaultParameters
        for (key, value) in manifest { table[key] = value }
        for (key, value) in shape { table[key] = value }
        return table
    }
}
