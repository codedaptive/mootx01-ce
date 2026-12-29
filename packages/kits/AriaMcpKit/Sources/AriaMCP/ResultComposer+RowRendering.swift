import AriaMCPWire
import Foundation

extension ResultComposer {
    // MARK: - Single row rendering

    /// Render one S1 row (six fixed columns, ARIA_MCP_SPEC §8.3).
    /// The score is mandatory; pass the actual score value.
    ///
    /// Column order: uuid · subject · bestSpan · sscFacts · eventTime · score%.4f
    public static func renderS1Row(_ row: CandidateRowData) -> String {
        let subjectText = normalizedSubject(row)
        let spanText = normalizedBestSpan(row, subjectNormalized: subjectText)
        let sscText = normalizeValue(row.sscFacts ?? "-")
        let scoreText = String(format: "%.4f", row.score ?? 0.0)
        return [row.id, subjectText, spanText, sscText,
                row.eventTime, scoreText].joined(separator: sep)
    }

    /// Render one S2 row (five fixed columns, no score, ARIA_MCP_SPEC §8.3).
    ///
    /// Column order: uuid · subject · bestSpan · sscFacts · eventTime
    public static func renderS2Row(_ row: CandidateRowData) -> String {
        let subjectText = normalizedSubject(row)
        let spanText = normalizedBestSpan(row, subjectNormalized: subjectText)
        let sscText = normalizeValue(row.sscFacts ?? "-")
        return [row.id, subjectText, spanText, sscText,
                row.eventTime].joined(separator: sep)
    }

    // MARK: - Private helpers

    /// Resolve the subject column text for S1/S2 rows.
    /// Absent subject renders '-'.
    private static func normalizedSubject(_ row: CandidateRowData) -> String {
        row.subject.map(normalizeValue) ?? "-"
    }

    /// Resolve the best-span column text for S1/S2 rows
    /// (`columnThreeText`). Absent text renders '-'.
    /// A text byte-identical to the subject (after normalization)
    /// also renders '-' — never repeated per §11.1 rule 2.
    private static func normalizedBestSpan(
        _ row: CandidateRowData,
        subjectNormalized: String
    ) -> String {
        guard let normalized = columnThreeText(row) else { return "-" }
        if normalized.isEmpty { return "-" }
        if normalized == subjectNormalized { return "-" }
        return normalized
    }
}
