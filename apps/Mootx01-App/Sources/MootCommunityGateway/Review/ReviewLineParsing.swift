import Foundation
import AriaMCPWire
import ServingLib

// MARK: - ReviewLineParsing (ARIA v2 data → ReviewItem)
//
// Every review surface supplies a one-line display summary and a structured v2
// envelope. Items come only from structuredContent.data; text is reserved for
// section notices. These are the data shapes decoded here and in
// ReviewLineParsing+Contradiction.swift and ReviewLineParsing+Records.swift:
//
//   theme_weather   weather: [{category, momentum}]
//   keystones       keystones: [{id, centrality, subject?, bestSpan?, eventTime?}]
//                   Gated rows contain only id and centrality and remain usable.
//   cohesion        considered, outliers: [drawer id]
//   drift           beforeCount, afterCount, drift: {jensenShannon, klDivergence}
//   contradiction   contradictsTunnels: [{id, lifecycle, sourceDrawerId?, targetDrawerId?}]
//                   conflictingFacts: [{subject, predicate, objects: [String]}]
//   fact_search     facts: [{fact_id, subject, predicate, object, event_time, …}]
//   read_journal    entries: [{agent_name, entry, written_at}]
//   memory_search   results: [{memory_id, subject?, excerpt?, score, event_time, …}]
//
// Missing required keys and malformed rows are skipped, never inferred from the
// display summary. Numeric magnitudes must be JSON numbers; unreadable values
// remain nil, not zero. Each item's provenance identifies its structured row.
// Journal and fact instants use the producers' plain ISO8601DateFormatter
// output (whole seconds); fact event_time supplies the end-of-day window filter.
// Weekly retire-ready groups resolve against fact-search rows; unmatched objects
// keep lens provenance and no fact id, so they remain visible but not actionable.

enum ReviewLineParsing {

    // MARK: Shared helpers

    /// The v2 envelope's data object. There is no text or unwrapped-row fallback.
    private static func data(_ response: ReviewToolResponse) -> [String: JSONValue]? {
        response.structured?.objectValue?["data"]?.objectValue
    }

    /// The rows belonging to one surface, in the producer's order.
    static func rows(_ response: ReviewToolResponse, key: String) -> [JSONValue] {
        data(response)?[key]?.arrayValue ?? []
    }

    /// JSON numeric values only: a numeric-looking string is not a wire number.
    private static func number(_ value: JSONValue?) -> Double? {
        switch value {
        case .integer(let value): return Double(value)
        case .double(let value): return value.isFinite ? value : nil
        default: return nil
        }
    }

    /// Fact and journal producers write whole-second ISO8601 instants.
    static func instant(_ raw: String) -> Date? {
        ISO8601DateFormatter().date(from: raw)
    }

    // MARK: theme_weather

    /// Per-category momentum, preserving the lens's ordering.
    static func themeWeather(_ response: ReviewToolResponse, _ context: ReviewProvenanceContext) -> [ReviewItem] {
        rows(response, key: "weather").enumerated().compactMap { ordinal, row in
            guard let object = row.objectValue,
                  let category = object["category"]?.stringValue, !category.isEmpty else { return nil }
            return ReviewItem(
                id: ReviewItem.makeID(surface: context.surface, subjectID: category, ordinal: ordinal),
                title: category,
                detail: category,
                subjectID: category,
                magnitude: number(object["momentum"]),
                provenance: context.provenance(
                    line: "structured row: data.weather[\(ordinal)] category=\(category)"))
        }
    }

    // MARK: keystones

    /// Load-bearing memories. Sparse gated rows keep their id and centrality;
    /// absent subjects and the server's no-subject marker both fall back to id.
    static func keystones(_ response: ReviewToolResponse, _ context: ReviewProvenanceContext) -> [ReviewItem] {
        rows(response, key: "keystones").enumerated().compactMap { ordinal, row in
            guard let object = row.objectValue,
                  let id = object["id"]?.stringValue, !id.isEmpty else { return nil }
            let subject = object["subject"]?.stringValue
            let title = subject == ARIAServerConstants.noSubjectMarker ? id : subject ?? id
            let span = object["bestSpan"]?.stringValue
            return ReviewItem(
                id: ReviewItem.makeID(surface: context.surface, subjectID: id, ordinal: ordinal),
                title: title,
                detail: span == "-" ? "" : span ?? "",
                subjectID: id,
                magnitude: number(object["centrality"]),
                provenance: context.provenance(
                    line: "structured row: data.keystones[\(ordinal)] id=\(id)"))
        }
    }

    // MARK: cohesion

    /// Lexical odd-ones-out: the outliers array carries drawer ids, not scores.
    static func cohesionOutliers(_ response: ReviewToolResponse, _ context: ReviewProvenanceContext) -> [ReviewItem] {
        rows(response, key: "outliers").enumerated().compactMap { ordinal, row in
            guard let id = row.stringValue, !id.isEmpty else { return nil }
            return ReviewItem(
                id: ReviewItem.makeID(surface: context.surface, subjectID: id, ordinal: ordinal),
                title: id,
                detail: id,
                subjectID: id,
                provenance: context.provenance(
                    line: "structured row: data.outliers[\(ordinal)] id=\(id)"))
        }
    }

    // MARK: drift

    /// Localization keys for the two divergence measures the drift lens reports.
    static let jensenShannonTitle = "review.item.jensenShannon"
    static let klDivergenceTitle = "review.item.klDivergence"

    /// A split with no memories on either side is not a finding, even though
    /// the producer reports two zero measures. Its summary becomes the notice.
    static func drift(_ response: ReviewToolResponse, _ context: ReviewProvenanceContext) -> [ReviewItem] {
        guard let object = data(response),
              case .integer(let before)? = object["beforeCount"],
              case .integer(let after)? = object["afterCount"],
              before >= 0, after >= 0, before > 0 || after > 0,
              let measures = object["drift"]?.objectValue else { return [] }
        let keys = [("jensenShannon", jensenShannonTitle), ("klDivergence", klDivergenceTitle)]
        return keys.enumerated().compactMap { ordinal, measure in
            let (key, title) = measure
            guard let value = measures[key] else { return nil }
            return ReviewItem(
                id: ReviewItem.makeID(surface: context.surface, subjectID: nil, ordinal: ordinal),
                title: title,
                detail: "beforeCount=\(before) afterCount=\(after)",
                magnitude: number(value),
                provenance: context.provenance(line: "structured row: data.drift.\(key)"))
        }
    }
}
