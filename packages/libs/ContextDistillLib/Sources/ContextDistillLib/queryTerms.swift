// Intent-atom layer (distill_plus_converter.py): query terms without query stopwords.

import Foundation

// MARK: - QUERY_STOPWORDS
// Mirrors QUERY_STOPWORDS in distill_plus_converter.py.
private let queryStopwords: Set<String> = {
    let extra: Set<String> = [
        "answer", "analyze", "check", "compare", "convert", "describe",
        "document", "explain", "extract", "find", "following", "identify",
        "list", "question", "review", "show", "summarize", "tell", "text",
        "verify", "write",
    ]
    return scoringStopwords.union(extra)
}()

// MARK: - queryTerms / atomTerms

/// Returns query-stopword-filtered normalized terms for `text`.
func queryTerms(_ text: String) -> Set<String> {
    Set(normalizedTerms(text).filter { $0.unicodeScalars.count >= 3 && !queryStopwords.contains($0) })
}
