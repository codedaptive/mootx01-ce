// Intent-span selection layer (distill_plus_converter.py): exact rendering of selected atoms.

import Foundation

// MARK: - renderExact

/// Renders selected atoms as a concatenated string, inserting gaps.
///
/// Gap policy: pure-whitespace gaps are preserved verbatim; a non-whitespace gap
/// becomes " " between two atoms of the same named-peer turn and "\n\n" otherwise.
///
/// Mirrors Python's ``_render_exact``.
/// Returns `(core, spans)` where spans are `[String: Any]` dicts with
/// atom_id, start, end, kind, speaker, dependencies, hard_required.
/// (UTF-8 byte offsets are added separately by portableSpanOffsets.)
public func renderExact(
    scalars: [Unicode.Scalar],
    atoms: [IntentAtom],
    selected: Set<Int>,
    hardIDs: Set<Int> = []
) -> (String, [[String: Any]]) {
    // Sort by (start, end) — mirrors Python's `sorted(..., key=lambda a: (a.start, a.end))`.
    let chosen = atoms.filter { selected.contains($0.atomID) }
        .sorted { ($0.start, $0.end) < ($1.start, $1.end) }
    var pieces: [String] = []
    var spans: [[String: Any]] = []
    var previousEnd: Int? = nil
    var previousAtom: IntentAtom? = nil
    let atomByID = Dictionary(uniqueKeysWithValues: atoms.map { ($0.atomID, $0) })

    func peerGroup(_ atom: IntentAtom?) -> Int? {
        guard let atom, atom.kind.hasPrefix("peer-") else { return nil }
        if atom.kind == "peer-speaker-prefix" { return atom.atomID }
        for dependency in atom.dependencies {
            if atomByID[dependency]?.kind == "peer-speaker-prefix" {
                return dependency
            }
        }
        return nil
    }

    for atom in chosen {
        if let prev = previousEnd, atom.start > prev {
            let gapScalars = Array(scalars[prev ..< atom.start])
            let gapIsWhitespace = gapScalars.allSatisfy { isPythonWhitespace($0) }
            let previousPeerGroup = peerGroup(previousAtom)
            let samePeerTurn = previousPeerGroup != nil && previousPeerGroup == peerGroup(atom)
            // v23 uses one space for an omitted non-whitespace gap inside the
            // same named-peer turn. Every v22 gap remains byte-identical.
            if gapIsWhitespace {
                pieces.append(scalarsToString(gapScalars))
            } else if samePeerTurn {
                pieces.append(" ")
            } else {
                pieces.append("\n\n")
            }
        }
        // atom.text is taken as-is; it is not re-checked against source[start..<end].
        pieces.append(atom.text)
        // Speaker is null in JSON when nil. NSNull() bridges correctly via JSONSerialization.
        let speakerValue: Any = atom.speaker.map { $0 as Any } ?? NSNull()
        spans.append([
            "atom_id": atom.atomID,
            "start": atom.start,
            "end": atom.end,
            "kind": atom.kind,
            "speaker": speakerValue,
            "dependencies": atom.dependencies,
            "hard_required": atom.hardRequired || hardIDs.contains(atom.atomID),
        ])
        previousEnd = atom.end
        previousAtom = atom
    }
    return (pieces.joined(), spans)
}
