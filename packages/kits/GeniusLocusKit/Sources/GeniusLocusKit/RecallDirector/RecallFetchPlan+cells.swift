// RecallFetchPlan+cells.swift
//
// Part of the PLAN stage of the union-best recall; RecallFetchPlan.swift's
// header gives what the plan decides and why.

import Foundation
import LocusKit
import SynapseKit

extension RecallFetchPlan {
    /// The needs table of `formula` under `parameters`.
    static func cells(formula: RecallFormula, parameters: [String: Float], _ inputs: Inputs) -> RecallNeeds {
        let hasQueryIntent = inputs.corpusPresent && (inputs.hasQueryText || inputs.queryEngramPresent)
        let k = inputs.frontierK

        // PROPOSE: the lanes the director runs, each under its own gate.
        var propose: Set<RecallSignal> = [.graph]
        var depth: [RecallSignal: Int] = [.graph: GeniusLocusKit.graphExpansionTotalCap]
        if !hasQueryIntent { propose.insert(.locus); depth[.locus] = k }
        if inputs.corpusPresent && inputs.hasQueryText {
            propose.insert(.bm25); depth[.bm25] = inputs.lexicalDepth
            propose.insert(.dense); depth[.dense] = k
        }
        if inputs.queryEngramPresent && inputs.vectorStorePresent && inputs.corpusPresent {
            propose.insert(.hamming); depth[.hamming] = k
        }
        if inputs.queryFingerprintPresent && inputs.vectorStorePresent {
            propose.insert(.fingerprint); depth[.fingerprint] = k
        }

        // CROSS: the column is scored under a directive of `apply`, under the
        // log (the whole pool), or when the formula reads it.
        let crossScope: RecallCrossScope = inputs.developerLog ? .wholePool
            : (inputs.rerankApply || formula.readsCross(parameters: parameters)) ? .budgetSlice : .off

        // FILL: the normalised columns every hit reports, always.
        var fill: Set<RecallSignal> = [.bm25, .hamming, .dense, .matrix, .graphScore, .preference]
        if hasQueryIntent && inputs.scopeNamed { fill.insert(.locus) }
        if inputs.spanAvailable && inputs.hasQueryText
            && (inputs.developerLog || formula.readsSpan(parameters: parameters)
                || inputs.scoring == .matrixAware || crossScope != .off) {
            fill.insert(.span)
        }
        if formula == .weighted || inputs.developerLog { fill.insert(.ratings) }
        if crossScope != .off { fill.insert(.cross) }

        // BODIES: tied rows always; the cross rows; the MMR under `.full`;
        // the returned rows unless the frame is bitmap-only.
        var bodies: RecallBodyRows = [.tieRows]
        if crossScope != .off { bodies.insert(.crossRows) }
        if inputs.hydration == .full { bodies.insert(.mmrRows) }
        if inputs.hydration != .bitmapOnly { bodies.insert(.returnedRows) }
        fill.insert(.bodies)

        return RecallNeeds(
            propose: propose, depth: depth, fill: fill, crossScope: crossScope,
            bodies: bodies, log: inputs.developerLog)
    }
}
