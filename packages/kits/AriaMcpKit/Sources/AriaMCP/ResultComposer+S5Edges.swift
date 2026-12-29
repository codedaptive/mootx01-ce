import AriaMCPWire
import Foundation

extension ResultComposer {
    // MARK: - S5 edge rows (§11.8)

    /// Render the S5 graph-edge surface.
    /// direction: "outgoing" | "incoming"
    ///
    /// Row shape: tunnelID · kind/label[(lifecycle)] · <S2 pick fields no score>
    public static func renderS5Edges(
        direction: String, edges: [EdgeRow]
    ) -> ComposedResult {
        let n = edges.count
        let noun = n == 1 ? "connection" : "connections"
        let header = "found \(n) \(direction) \(noun), one per line"
        var lines = [header]
        for edge in edges {
            let kindField: String
            if let lc = edge.lifecycle, lc != "active" {
                kindField = "\(edge.kindLabel) (\(lc))"
            } else {
                kindField = edge.kindLabel
            }
            // Far endpoint: S2 pick fields (five columns: id, subject, span, SSC facts, event time)
            let far = renderS2Row(edge.farEndpoint)
            // Normalize tunnelID and kindField so embedded separators or
            // newlines (e.g. free-text tunnel labels) cannot split the row.
            let row = [normalizeValue(edge.tunnelID), normalizeValue(kindField), far].joined(separator: sep)
            lines.append(row)
        }
        return ComposedResult(text: lines.joined(separator: "\n"))
    }
}
