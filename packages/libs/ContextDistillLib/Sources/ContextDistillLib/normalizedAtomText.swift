// Intent-atom layer (distill_plus_converter.py): normalized atom text.

import Foundation

// MARK: - normalizedAtomText

/// Returns normalized text for deduplication.
///
/// Mirrors Python's ``_normalized_atom_text``.
func normalizedAtomText(_ atom: IntentAtom) -> String {
    var text = atom.text
    if atom.kind == "list-item" || atom.kind == "answer-list-item" {
        if atom.kind == "answer-list-item" {
            if let (_, bodyOff) = knownSpeakerAtom(text) {
                text = String(text.unicodeScalars.dropFirst(bodyOff))
            }
        }
        let sc = Array(text.unicodeScalars)
        let markerMatches = listMarkerREFinditer(sc)
        if !markerMatches.isEmpty {
            text = scalarsToString(sc, markerMatches[0].end ..< sc.count)
        }
    }
    var collapsed = ""
    var lastWasSpace = false
    for s in text.unicodeScalars {
        if isPythonWhitespace(s) {
            if !lastWasSpace { collapsed += " " }
            lastWasSpace = true
        } else {
            collapsed.unicodeScalars.append(s)
            lastWasSpace = false
        }
    }
    return String(String.UnicodeScalarView(pyCasefold(pyStrip(Array(collapsed.unicodeScalars)))))
}
