// Intent-atom layer (distill_plus_converter.py): answer sub-atoms.

import Foundation

// MARK: - appendAnswerSubatoms

/// Appends exact semantic subunits for one substantive answer turn.
///
/// Mirrors Python's ``_append_answer_subatoms``.
/// Returns `(addedIDs, unsupportedKinds)`.
func appendAnswerSubatoms(
    _ atoms: inout [IntentAtom],
    scalars: [Unicode.Scalar],
    turn: SpeakerTurn,
    dependencies: [Int]
) -> ([Int], [String]) {
    let (parts, unsupported) = structuredAtoms(scalars, start: turn.start, stop: turn.end)
    var ids: [Int] = []
    let baseID = atoms.count

    for (partIndex, part) in parts.enumerated() {
        let partDeps = part.dependencies.map { baseID + $0 }
        var partKind = part.kind
        if partIndex == 0, let (_, bodyOff) = knownSpeakerAtom(part.text) {
            let afterLabel = String(part.text.unicodeScalars.dropFirst(bodyOff))
            if isListLine(afterLabel) { partKind = "list-item" }
        }
        // Merge turn-level dependencies (order-preserving dedup)
        var allDeps = dependencies
        for dep in partDeps { if !allDeps.contains(dep) { allDeps.append(dep) } }

        let atom = appendExactAtom(
            &atoms, scalars: scalars, start: part.start, end: part.end,
            kind: "answer-\(partKind)", speaker: turn.speaker,
            dependencies: allDeps, hardRequired: false
        )
        ids.append(atom.atomID)
    }

    if ids.isEmpty {
        let atom = appendExactAtom(
            &atoms, scalars: scalars, start: turn.start, end: turn.end,
            kind: "answer-turn", speaker: turn.speaker,
            dependencies: dependencies, hardRequired: false
        )
        ids.append(atom.atomID)
    }
    return (ids, unsupported)
}
