import Foundation
import AriaMCPWire
import ServingLib

// MARK: - Shared argument builders
//
// One place per surface where its argument dictionary is composed, so all four
// builders call each lens with the same shape and a schema change lands once.

extension ReviewBuilder {

    /// `moot_lens_theme_weather` — default half-life (7 days) left implicit so the
    /// substrate owns the default.
    var themeWeatherArguments: [String: JSONValue] { [:] }

    /// `moot_lens_keystones` — wing is required by the tool; topK is clamped
    /// server-side at 500.
    var keystoneArguments: [String: JSONValue] {
        [
            "wing": .string(configuration.wing),
            "topK": .integer(Int64(configuration.keystoneCount)),
        ]
    }

    /// `moot_lens_cohesion` — no arguments; the producer owns its threshold.
    var cohesionArguments: [String: JSONValue] { [:] }

    /// `moot_lens_contradiction` — takes no arguments beyond the estate.
    var contradictionArguments: [String: JSONValue] { [:] }

    /// `moot_memory_search` — hybrid recall of the review's context query.
    var recallArguments: [String: JSONValue] {
        [
            "query": .string(configuration.contextQuery),
            "limit": .integer(Int64(configuration.searchLimit)),
        ]
    }

    /// `moot_fact_search` — window facts server-side before applying the row cap.
    /// Round bounds outward for whole-second wire instants; `withinWindow` clips
    /// the returned facts to the exact review window.
    func factArguments(window: ReviewWindow) -> [String: JSONValue] {
        let start = Date(timeIntervalSince1970: floor(window.start.timeIntervalSince1970))
        let end = Date(timeIntervalSince1970: ceil(window.end.timeIntervalSince1970))
        return [
            "limit": .integer(Int64(configuration.searchLimit)),
            "start_date": .string(ReviewSchedule.iso8601(start)),
            "end_date": .string(ReviewSchedule.iso8601(end)),
        ]
    }

    /// `moot_read_journal` — bounded read; agent selection is client-side.
    var journalArguments: [String: JSONValue] {
        ["limit": .integer(Int64(configuration.journalEntryCount))]
    }

    /// `moot_lens_drift` — splits before/after at the review window's start.
    func driftArguments(splitAt: Date) -> [String: JSONValue] {
        ["splitAt": .string(ReviewSchedule.iso8601(splitAt))]
    }

    /// Keep dated items inside the window: fact event_time or journal written_at.
    /// Items with no decoded instant remain eligible. Recall sections use the
    /// producer's ordering and do not apply this window predicate.
    func withinWindow(_ window: ReviewWindow) -> (ReviewItem) -> Bool {
        { item in
            guard let occurredAt = item.occurredAt else { return true }
            return window.contains(occurredAt)
        }
    }
}
