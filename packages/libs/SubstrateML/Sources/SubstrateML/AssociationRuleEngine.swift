// AssociationRuleEngine.swift
//
// Part of pairwise association-rule mining; the overview is in AssociationRuleMining.swift.

import SubstrateTypes

/// Pure pairwise rule-mining core. Internal so the conformance tests
/// can call it directly; the public `mineAssociationRules` is the thin
/// wrapper.
///
/// No estate, no clocks, no randomness — every output is a
/// deterministic function of the inputs.
internal enum AssociationRuleEngine {

    /// Mines rules in a single ordered pass over `matrix.entries`.
    ///
    /// `entries` is canonically sorted by `CooccurrenceKey.packed`
    /// ascending — i.e. lexicographically on (fieldI, valueI,
    /// fieldJ, valueJ) — which IS ascending packed
    /// (antecedent, consequent) order. Emitting during the ordered
    /// scan therefore yields the documented output order with no
    /// explicit sort.
    static func mine(
        matrix: MatrixO,
        activeRowCount: Int64,
        thresholds: MiningThresholds
    ) -> [AssociationRule] {
        // Two-pass over the same canonical scan, kept in one body so
        // the conformance-critical control flow (guard order, gate
        // order, emission order) reads top to bottom.
        // N <= 0: no population to measure support against.
        guard activeRowCount > 0 else { return [] }
        let n = Double(activeRowCount)

        // Pass 1 — single-item support off the retained diagonal:
        // O[A,A] for every item the matrix has seen alone or with
        // others. (`applyRow` writes the diagonal on every row, so
        // any item with presence has a diagonal cell.)
        var singleSupport: [Item: Int64] = [:]
        for entry in matrix.entries {
            let key = entry.key
            if key.fieldI == key.fieldJ && key.valueI == key.valueJ {
                singleSupport[Item(field: key.fieldI, value: key.valueI)] = entry.count
            }
        }

        // Pass 2 — emit rules from off-diagonal cells, in entry
        // (= packed-key) order.
        var rules: [AssociationRule] = []
        for entry in matrix.entries {
            let key = entry.key
            let antecedent = Item(field: key.fieldI, value: key.valueI)
            let consequent = Item(field: key.fieldJ, value: key.valueJ)

            // The diagonal is support storage, not a rule: an A → A
            // self-rule has confidence ≡ 1 and is excluded.
            if antecedent == consequent { continue }

            // O[A,A] == 0: the antecedent has no single-item support
            // to condition on. O[B,B] == 0: the consequent has no
            // base rate for lift/conviction. Either way, skip.
            guard let countAA = singleSupport[antecedent], countAA > 0 else { continue }
            guard let countBB = singleSupport[consequent], countBB > 0 else { continue }

            let countAB = Double(entry.count)
            let support = countAB / n
            let confidence = countAB / Double(countAA)

            // Threshold gates — below-threshold rules are dropped.
            guard support >= thresholds.minSupport,
                  confidence >= thresholds.minConfidence else { continue }

            let lift = (countAB * n) / (Double(countAA) * Double(countBB))
            let leverage = countAB / n
                - (Double(countAA) / n) * (Double(countBB) / n)
            let conviction: Double
            if confidence == 1.0 {
                // The consequent never fails to follow the
                // antecedent — conviction's denominator is zero.
                conviction = .infinity
            } else {
                conviction = (1.0 - Double(countBB) / n) / (1.0 - confidence)
            }

            rules.append(AssociationRule(
                antecedent: antecedent,
                consequent: consequent,
                support: support,
                confidence: confidence,
                lift: lift,
                conviction: conviction,
                leverage: leverage
            ))
        }

        return rules
    }
}
