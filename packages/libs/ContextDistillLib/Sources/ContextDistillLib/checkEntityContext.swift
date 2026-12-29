// Intent-span selection layer (distill_plus_converter.py): source-context check for entity trailer values.

import Foundation

// Entity non-name values and prefixes (mirrors Python constants).
private let entityNonNameValues: Set<String> = [
    "absolutely", "acknowledged", "certainly", "correct", "exactly",
    "got it", "great", "hello", "no", "noted", "okay", "perfect",
    "received", "right", "sounds good", "sure", "thanks",
    "thank you", "understood", "yes", "you're welcome", "you are welcome",
]

private let entityNonNamePrefixes: Set<String> = [
    "analyze", "answer", "check", "compare", "convert", "describe",
    "determine", "explain", "extract", "find", "identify", "list",
    "please", "provide", "review", "show", "summarize", "tell", "verify",
    "write",
]

private let entityCueWords: [String] = [
    "called", "named", "project", "company", "person", "store", "city", "brand", "organization",
]

private let entitySubjectCueWords: [String] = [
    "agreed", "approved", "asked", "attended", "bought", "chose", "decided",
    "discovered", "joined", "lives", "moved", "ordered", "owns", "planned",
    "prefers", "said", "shipped", "works",
]

// MARK: - Entity / place / date / quantity context checks

/// Mirrors Python's entity-context validation in ``project_intent_trailer``.
func checkEntityContext(
    scalars: [Unicode.Scalar],
    value: String,
    occurrences: [(start: Int, end: Int)]
) -> String? {
    let valueLower = scalarsToString(pyCasefold(pyStrip(Array(value.unicodeScalars))))
    if entityNonNameValues.contains(valueLower) { return "unsafe-entity-context" }

    // Mirror Python: value_terms[0] in ENTITY_NON_NAME_PREFIXES
    let valueTerms = normalizedTerms(value)
    if let firstTerm = valueTerms.first, entityNonNamePrefixes.contains(firstTerm) {
        return "unsafe-entity-context"
    }

    let capitalized_any = occurrences.contains { occ in
        occ.start < scalars.count && pyIsUpper(scalars[occ.start])
    }
    let capitalized = occurrences.contains { occ in
        occ.start < scalars.count && pyIsUpper(scalars[occ.start])
        && !sentenceInitial(scalars: scalars, start: occ.start)
    }

    let cue = hasEntityCue(scalars: scalars, value: value)
    let subjectCue = capitalized_any && hasEntitySubjectCue(scalars: scalars, value: value)

    if !capitalized && !cue && !subjectCue {
        return "unsafe-entity-context"
    }
    return nil
}

// MARK: - Cue-search helpers (hand-written scanners replacing regex)

/// Checks for ENTITY_CUE word followed by optional "the " then the entity value.
/// Mirror: `re.search(rf"\b{ENTITY_CUE}\s+(?:the\s+)?{re.escape(value)}\b", source, re.IGNORECASE)`
private func hasEntityCue(scalars: [Unicode.Scalar], value: String) -> Bool {
    for cue in entityCueWords {
        if searchCuePrecededByWordBoundary(scalars: scalars, cue: cue, value: value, optionalThe: true) {
            return true
        }
    }
    return false
}

/// Checks for entity value followed by ENTITY_SUBJECT_CUE word.
/// Mirror: `re.search(rf"\b{re.escape(value)}\s+{ENTITY_SUBJECT_CUE}\b", source, re.IGNORECASE)`
private func hasEntitySubjectCue(scalars: [Unicode.Scalar], value: String) -> Bool {
    for cue in entitySubjectCueWords {
        if searchValueFollowedByCue(scalars: scalars, value: value, cue: cue) {
            return true
        }
    }
    return false
}

/// Searches for `\bvalue\s+cue\b` (case-insensitive).
private func searchValueFollowedByCue(
    scalars: [Unicode.Scalar],
    value: String,
    cue: String
) -> Bool {
    let n = scalars.count
    let valueSc = Array(value.unicodeScalars)
    let cueSc = Array(cue.unicodeScalars)
    let valueLen = valueSc.count
    let cueLen = cueSc.count

    for i in 0 ..< n {
        if i > 0 && isPythonWordChar(scalars[i - 1]) { continue }
        guard i + valueLen <= n else { continue }
        var vMatch = true
        for k in 0 ..< valueLen {
            if !pyIgnoreCaseEqual(scalars[i + k], valueSc[k]) { vMatch = false; break }
        }
        guard vMatch else { continue }
        let afterValue = i + valueLen
        if afterValue < n && isPythonWordChar(scalars[afterValue]) { continue }
        var j = afterValue
        guard j < n && isPythonWhitespace(scalars[j]) else { continue }
        while j < n && isPythonWhitespace(scalars[j]) { j += 1 }
        guard j + cueLen <= n else { continue }
        var cMatch = true
        for k in 0 ..< cueLen {
            if !pyIgnoreCaseEqual(scalars[j + k], cueSc[k]) { cMatch = false; break }
        }
        guard cMatch else { continue }
        let endIdx = j + cueLen
        if endIdx < n && isPythonWordChar(scalars[endIdx]) { continue }
        return true
    }
    return false
}
