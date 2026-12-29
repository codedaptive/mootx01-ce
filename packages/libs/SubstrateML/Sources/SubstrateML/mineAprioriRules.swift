// mineAprioriRules.swift
//
// Part of the Apriori association-rule engine; the overview is in AprioriMining.swift.

import SubstrateTypes

// MARK: - Public free function

/// Mines multi-antecedent association rules from row-replay data.
///
/// Thin wrapper over `AprioriMining.mine` for call sites that prefer
/// a free-function API consistent with `mineAssociationRules`.
public func mineAprioriRules(
    rows: [RowAttributeView],
    thresholds: AprioriThresholds
) -> [AprioriRule] {
    AprioriMining.mine(rows: rows, thresholds: thresholds)
}
