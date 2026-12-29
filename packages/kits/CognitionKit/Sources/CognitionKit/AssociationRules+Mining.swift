import Foundation
import GeniusLocusKit
import LocusKit
import NeuronKit
import SubstrateML
import SubstrateTypes

extension AssociationRules {
    func run(
        input: Input,
        estate: EstateHandle,
        reads: some RecipeEstateReads
    ) async throws -> Output {
        try verifyCapabilities(required: requiredCapabilities)

        let drawers = try await reads.recall(estate, input.frame, now: input.now)
        let drawerCount = drawers.count

        guard drawerCount > 0 else {
            return Output(rules: [], drawerCount: 0, labelOverflow: false)
        }

        // 2. Build the per-call label vocabulary: "axis:caseName" strings in
        // the label vocabulary (case-name rule in the AssociationRules.swift header; SPEC § 4.3 facets).
        let (labels, labelOverflow) = buildLabelTable(from: drawers)

        // 3. Build MatrixO from the recalled set.
        var matrix = MatrixO()
        let maxLabel = UInt8(labels.count - 1)
        for drawer in drawers {
            let fieldValues = drawerFieldValues(drawer, labels: labels, maxIndex: maxLabel)
            matrix.applyRow(delta: 1, fieldValues: fieldValues)
        }

        // 4. Mine association rules (engine owns all metric computation).
        let rawRules = mineAssociationRules(
            matrix: matrix,
            activeRowCount: Int64(drawerCount),
            thresholds: input.thresholds)

        // 5. Relabel the engine's Item indices to label strings, and attach
        // exemplar drawer ids per rule. The engine aggregates rows and cannot
        // name the supporting drawers, so the recipe does it here: each rule
        // takes the first `associationExemplarCap` drawers (recall order)
        // whose labels contain both sides.
        let drawerLabelSets: [(id: String, labels: Set<String>)] =
            drawers.map { ($0.id, Set(drawerLabels($0))) }
        let results: [AssociationRuleResult] = rawRules.compactMap { rule in
            let ai = Int(rule.antecedent.field)
            let ci = Int(rule.consequent.field)
            guard ai < labels.count, ci < labels.count else { return nil }
            let antLabel = labels[ai]
            let conLabel = labels[ci]
            let exemplars = drawerLabelSets.lazy
                .filter { $0.labels.contains(antLabel) && $0.labels.contains(conLabel) }
                .prefix(associationExemplarCap)
                .map(\.id)
            return AssociationRuleResult(
                antecedent: antLabel,
                consequent: conLabel,
                support: rule.support,
                confidence: rule.confidence,
                lift: rule.lift,
                conviction: rule.conviction,
                leverage: rule.leverage,
                exemplarDrawerIDs: Array(exemplars))
        }

        return Output(rules: results, drawerCount: drawerCount, labelOverflow: labelOverflow)
    }
}

/// Capacity constant: MatrixO requires field < 64 (6-bit field index).
private let maxFieldCount = 64

/// Build a sorted, deduplicated label array from the recalled drawer set.
/// Returns the label array (up to `maxFieldCount` entries) and whether
/// the distinct-label count exceeded the cap.
private func buildLabelTable(from drawers: [Drawer]) -> ([String], Bool) {
    var seen = Set<String>()
    for drawer in drawers {
        for label in drawerLabels(drawer) {
            seen.insert(label)
        }
    }
    let sorted = seen.sorted()
    let overflow = sorted.count > maxFieldCount
    let capped = overflow ? Array(sorted.prefix(maxFieldCount)) : sorted
    return (capped, overflow)
}

/// The `(field, value)` presence items for a drawer under the given label table.
/// A label present in the drawer contributes `field = labelIndex` and `value = 1`.
/// Labels absent from the table (overflow) are dropped.
private func drawerFieldValues(
    _ drawer: Drawer,
    labels: [String],
    maxIndex: UInt8
) -> [(field: UInt8, value: UInt8)] {
    // Linear scan: the table holds at most 64 labels, so an index map is not needed.
    let drawerLabelSet = drawerLabels(drawer)
    var result: [(field: UInt8, value: UInt8)] = []
    result.reserveCapacity(drawerLabelSet.count)
    for label in drawerLabelSet {
        if let idx = labels.firstIndex(of: label) {
            let field = UInt8(idx) // idx < maxFieldCount ≤ 64, so the cast is safe.
            result.append((field: field, value: 1))
        }
    }
    return result
}
