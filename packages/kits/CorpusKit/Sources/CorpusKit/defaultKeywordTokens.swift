// defaultKeywordTokens.swift
//
// The canonical CorpusKit keyword tokenizer.

/// The single canonical keyword tokenizer for CorpusKit: lowercase, keep runs
/// of Unicode-alphabetic + ASCII-digit scalars, split on everything else.
///
/// Used by BM25 (via the `Tokenizer.keywordTokens` default in Tokenizer+Defaults.swift) AND by every
/// distributional embedding provider (RI/LSA) so the lexical and dense
/// lanes can never tokenize differently. Changing this invalidates the
/// providers' committed conformance vectors (regenerate on both ports).
public func defaultKeywordTokens(_ text: String) -> [String] {
    var out: [String] = []
    scanKeywordTokens(text) { _, token in out.append(token) }
    return out
}
