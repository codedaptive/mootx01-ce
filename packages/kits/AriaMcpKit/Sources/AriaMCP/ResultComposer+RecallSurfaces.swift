import AriaMCPWire
import Foundation

extension ResultComposer {
    // MARK: - Vague recall (§11.2)

    /// Render the two-tier vague-recall surface:
    ///   "found N vague summaries|summary, one per line"  + summary rows
    ///   "found M hydrated originals|original, one per line" + original rows
    /// Both headers use their own singular/plural form.
    public static func renderVagueRecall(
        summaries: [CandidateRowData],
        originals: [CandidateRowData],
        control: ControlSignals
    ) -> ComposedResult {
        let ns = summaries.count
        let no = originals.count
        let sumHeader = ns == 1
            ? "found 1 vague summary, one per line"
            : "found \(ns) vague summaries, one per line"
        let origHeader = no == 1
            ? "found 1 hydrated original, one per line"
            : "found \(no) hydrated originals, one per line"
        var lines: [String] = [sumHeader]
        lines.append(contentsOf: summaries.map(renderS1Row))
        lines.append(origHeader)
        lines.append(contentsOf: originals.map(renderS1Row))
        lines.append(contentsOf: controlLines(for: control))
        let allRows = summaries + originals
        return ComposedResult(
            text: lines.joined(separator: "\n"),
            structured: structuredS1(rows: allRows, control: control))
    }

    // MARK: - Distilled recall (§11.2)

    /// Render the distilled recall surface: each row followed by its inline
    /// distilled text as a four-space indented unlabeled continuation.
    /// Every row renders — ContextDistillLib runs at read time, so there is
    /// no fallback path and no "not yet distilled" state.
    public static func renderDistilledRecall(
        rows: [CandidateRowData],
        control: ControlSignals
    ) -> ComposedResult {
        let n = rows.count
        let header = n == 1
            ? "found 1 candidate memory, one per line"
            : "found \(n) candidate memories, one per line"
        var lines: [String] = [header]
        for row in rows {
            lines.append(renderS1Row(row))
            if let distilledText = row.distilled {
                lines.append("    \(distilledText)")
            }
        }
        lines.append(contentsOf: controlLines(for: control))
        return ComposedResult(
            text: lines.joined(separator: "\n"),
            structured: structuredS1(rows: rows, control: control))
    }

    // MARK: - Federated recall (§11.2)

    /// Render the federated recall surface: one section per estate with
    /// `estate: <name> [<uuid>]` header before each S1 block.
    public static func renderFederatedRecall(
        estates: [FederatedSection]
    ) -> ComposedResult {
        var lines: [String] = []
        var allRows: [CandidateRowData] = []
        for section in estates {
            lines.append("estate: \(section.estateName) [\(section.estateID)]")
            let n = section.rows.count
            let h = n == 1
                ? "found 1 candidate memory, one per line"
                : "found \(n) candidate memories, one per line"
            lines.append(h)
            lines.append(contentsOf: section.rows.map(renderS1Row))
            lines.append(contentsOf: controlLines(for: section.control))
            allRows.append(contentsOf: section.rows)
        }
        // Structured: all rows combined (per §8.9, one entry per rendered row).
        return ComposedResult(
            text: lines.joined(separator: "\n"),
            structured: .object([
                "results": .array(allRows.map { structuredRowObject($0) }),
            ]))
    }
}
