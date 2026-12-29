// Intent-atom layer (distill_plus_converter.py): answer coverage atom IDs.

import Foundation

// MARK: - answerCoverageIDs

/// Returns deterministic topical coverage for a substantive answer.
///
/// Mirrors Python's ``_answer_coverage_ids``.
func answerCoverageIDs(atoms: [IntentAtom], answerIDs: [Int]) -> Set<Int> {
    let distinct = distinctAnswerIDs(atoms: atoms, answerIDs: answerIDs)
    let candidates = distinct.filter { atoms[$0].kind != "answer-heading" }
    guard !candidates.isEmpty else { return [] }

    let best = candidates.max { a, b in
        let ra = intentRelevance(atoms[a])
        let rb = intentRelevance(atoms[b])
        if ra != rb { return ra < rb }
        return atoms[a].start > atoms[b].start
    }!
    var covered: Set<Int> = [best]

    for id in candidates where atoms[id].kind == "answer-list-item" { covered.insert(id) }

    for headingID in answerIDs where atoms[headingID].kind == "answer-heading" {
        let children = candidates.filter { atoms[$0].dependencies.contains(headingID) }
        if let bestChild = children.max(by: {
            let ra = intentRelevance(atoms[$0])
            let rb = intentRelevance(atoms[$1])
            return ra != rb ? ra < rb : atoms[$0].start > atoms[$1].start
        }) {
            covered.insert(bestChild)
        }
    }
    return covered
}
