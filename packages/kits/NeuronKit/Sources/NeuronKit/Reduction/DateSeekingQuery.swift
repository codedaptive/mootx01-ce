// DateSeekingQuery.swift
//
// Detection of a query that asks for a date (the scanner fork beside `parseQueryDateExpression`, QueryDateWindow.swift).

import Foundation

/// True when the query ASKS FOR a date rather than stating one ("When did
/// Melanie go camping?", "What date was the gala?") — the scanner
/// fork (DECISION_DENSE_LANE_ENRICHMENT program). Deterministic token-
/// bigram scan; a query can be date-seeking AND carry an absolute date
/// ("When in 2023 did…"), in which case the parsed window wins upstream.
public func isDateSeekingQuery(_ query: String) -> Bool {
    let tokens = query.lowercased().split(separator: " ").map {
        $0.trimmingCharacters(in: CharacterSet(charactersIn: ".,!?;:()'\""))
    }
    // "how long ago" — the one trigram form.
    for i in 0..<max(tokens.count, 2) - 2 where tokens.count >= 3 {
        if tokens[i] == "how" && tokens[i + 1] == "long" && tokens[i + 2] == "ago" {
            return true
        }
    }
    guard tokens.count >= 2 else { return false }
    for i in 0..<(tokens.count - 1) {
        let a = tokens[i], b = tokens[i + 1]
        if a == "when" && (b == "did" || b == "was" || b == "will" || b == "is") {
            return true
        }
        if (a == "what" || a == "which") && (b == "date" || b == "day" || b == "year" || b == "month") {
            return true
        }
    }
    return false
}
