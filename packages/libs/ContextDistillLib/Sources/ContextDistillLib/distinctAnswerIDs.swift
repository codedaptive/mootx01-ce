// Intent-atom layer (distill_plus_converter.py): distinct answer atom IDs.

import Foundation

// MARK: - distinctAnswerIDs

/// Returns de-duplicated answer IDs (by normalized text).
func distinctAnswerIDs(atoms: [IntentAtom], answerIDs: [Int]) -> [Int] {
    var seen = Set<String>()
    return answerIDs.filter { id in
        guard id < atoms.count else { return false }
        let norm = normalizedAtomText(atoms[id])
        return seen.insert(norm).inserted
    }
}
