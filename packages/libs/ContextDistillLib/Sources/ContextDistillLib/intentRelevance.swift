// Intent-atom layer (distill_plus_converter.py): the intent relevance of an atom.

import Foundation

// MARK: - ACTION_WORDS and ACTION_STEMS
// Mirrors ACTION_WORDS and ACTION_STEMS in distill_plus_converter.py.
private let actionWords: [String] = [
    "agreed", "approved", "assigned", "build", "built", "cancel", "changed",
    "choose", "decided", "deliver", "due", "failed", "fixed", "launch",
    "must", "need", "planned", "prefer", "preferred", "prefers",
    "preference", "favorite", "routine", "regularly", "usually", "required",
    "ship", "shipped", "should", "started", "stop", "will", "won't",
]

// Stems of ACTION_WORDS, computed once at module load (mirrors ACTION_STEMS).
private let actionStems: Set<String> = {
    var stems = Set<String>()
    for word in actionWords {
        for term in normalizedTerms(word) {
            stems.insert(term)
        }
    }
    return stems
}()

// MARK: - intentRelevance

/// Scores an atom for intent-span selection and answer coverage.
///
/// Mirrors Python's ``_intent_relevance``.
func intentRelevance(_ atom: IntentAtom) -> Int {
    let terms = atomTerms(atom)
    let sc = Array(atom.text.unicodeScalars)
    var score = terms.count * 10
    score += dateREFinditer(sc).count * 160
    score += numberREFinditer(sc).count * 100
    score += terms.filter { actionStems.contains($0) }.count * 140
    let kindBonus: [String: Int] = [
        "fenced-code": 300, "indented-code": 300, "table": 280,
        "diagram": 240, "list-item": 220, "heading": 180,
        "answer-fenced-code": 300, "answer-indented-code": 300,
        "answer-table": 280, "answer-diagram": 240,
        "answer-list-item": 220, "answer-heading": 180,
    ]
    score += kindBonus[atom.kind] ?? 0
    return score
}
