import AriaMCPWire
import Foundation
import ServingLib

extension ResultComposer {
    // MARK: - Synthesis document (§11.4)

    /// Render the grounded synthesis document.
    /// When cueTerms is nil, the `query:` line is omitted (whole-estate form).
    /// No scaffold fields (no `summary:`, `patterns:`, etc. labels).
    public static func renderSynthesis(_ data: SynthesisData) -> ComposedResult {
        let count = data.drawerCount
        let drawer = count == 1 ? "drawer" : "drawers"
        var lines: [String] = ["grounded_synthesis: \(count) \(drawer)"]
        if let cues = data.cueTerms {
            lines.append("query: \(cues.joined(separator: ", "))")
        }
        lines.append(data.summary)
        // Candidate section: S1 sub-block (header + rows).
        let n = data.rows.count
        let candidateHeader = n == 1
            ? "found 1 candidate memory, one per line"
            : "found \(n) candidate memories, one per line"
        lines.append(candidateHeader)
        lines.append(contentsOf: data.rows.map(renderS1Row))
        lines.append(contentsOf: controlLines(for: data.control))

        // Structured: top-level cues + summary + results.
        var structObj: [String: JSONValue] = [
            "results": .array(data.rows.map { structuredRowObject($0) }),
        ]
        if let cues = data.cueTerms {
            structObj["cues"] = .array(cues.map { .string($0) })
        }
        structObj["summary"] = .string(data.summary)
        if let caps = structuredCapabilities(for: data.control) {
            structObj["capabilities"] = caps
        }
        return ComposedResult(
            text: lines.joined(separator: "\n"),
            structured: .object(structObj))
    }
}
