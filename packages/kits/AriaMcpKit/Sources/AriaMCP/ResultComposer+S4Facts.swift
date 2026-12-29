import AriaMCPWire
import Foundation

extension ResultComposer {
    // MARK: - S4 fact rows (§11.7)

    /// Render the S4 fact-search surface: six fixed columns.
    ///   factID · subject · predicate · object · sourceDrawerUUID|-  · filedAt
    public static func renderS4FactSearch(facts: [FactSearchRow]) -> ComposedResult {
        let n = facts.count
        let header = n == 1
            ? "found 1 fact, one per line"
            : "found \(n) facts, one per line"
        var lines = [header]
        for fact in facts {
            let source = fact.sourceDrawerID ?? "-"
            // Normalize S4 fields so embedded newlines cannot split the row
            // and embedded separators cannot add ghost columns (S4 parser
            // comment in MinerEngine explains the defence strategy).
            let row = [normalizeValue(fact.factID),
                       normalizeValue(fact.subject),
                       normalizeValue(fact.predicate),
                       normalizeValue(fact.object),
                       normalizeValue(source),
                       normalizeValue(fact.filedAt)].joined(separator: sep)
            lines.append(row)
        }
        return ComposedResult(text: lines.joined(separator: "\n"))
    }

    /// Render the S4 fact-timeline surface: seven time-major columns.
    ///   filedAt · lifecycle · factID · subject · predicate · object · source|-
    public static func renderS4FactTimeline(facts: [FactTimelineRow]) -> ComposedResult {
        let n = facts.count
        let header = "fact timeline: \(n) fact\(n == 1 ? "" : "s") in filing order (active and retired)"
        var lines = [header]
        for fact in facts {
            let source = fact.sourceDrawerID ?? "-"
            let row = [fact.filedAt, fact.lifecycle, fact.factID,
                       fact.subject, fact.predicate, fact.object,
                       source].joined(separator: sep)
            lines.append(row)
        }
        return ComposedResult(text: lines.joined(separator: "\n"))
    }
}
