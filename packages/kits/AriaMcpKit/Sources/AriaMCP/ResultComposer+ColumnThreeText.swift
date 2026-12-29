// ResultComposer+ColumnThreeText.swift
//
// Column 3 text for S1/S2 candidate rows, before the subject rule.
// Tested through the renderers: SpanTextRowTests.

extension ResultComposer {
    /// Column 3 before rule 2: the normalized span text when it is non-empty,
    /// whole (the span's word range already bounds it, S-495), else the first
    /// sentence of `bestSpan`; nil when neither is present.
    static func columnThreeText(_ row: CandidateRowData) -> String? {
        if let spanText = row.spanText {
            let normalized: String = normalizeValue(spanText)
            if !normalized.isEmpty { return normalized }
        }
        return row.bestSpan.map(truncateFirstSentence)
    }
}
