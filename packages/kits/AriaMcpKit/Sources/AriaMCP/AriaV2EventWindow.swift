import Foundation
import LocusKit
import ServingLib

enum AriaV2EventWindow {
    @TaskLocal static var call: AriaV2EventWindowCall?

    /// Both bounds are inclusive instants; either may be open.
    struct Window: Sendable, Equatable {
        let start: Date?
        let end: Date?

        /// True when `date` lies inside the window (inclusive at both ends).
        func contains(_ date: Date) -> Bool {
            if let start, date < start { return false }
            if let end, date > end { return false }
            return true
        }

        /// The frame predicates for this window, in the order the frame
        /// applies them. Empty only for a fully open window, which the door
        /// never produces.
        var filters: [Filter] {
            var out: [Filter] = []
            if let start { out.append(.eventAfter(start)) }
            if let end { out.append(.eventBefore(end)) }
            return out
        }

        /// ANDs the window into an operation's base filter.
        func apply(to filter: Filter) -> Filter {
            let extra = filters
            return extra.isEmpty ? filter : .all([filter] + extra)
        }

        /// Narrows a lens's own explicit window to its overlap with this one.
        /// Returns nil when the two do not overlap at all.
        func intersect(_ range: ClosedRange<Date>) -> ClosedRange<Date>? {
            let lower = start.map { max($0, range.lowerBound) } ?? range.lowerBound
            let upper = end.map { min($0, range.upperBound) } ?? range.upperBound
            return lower <= upper ? lower...upper : nil
        }
    }

    enum State: Sendable, Equatable {
        /// Neither argument was given on this call.
        case absent
        case window(Window)
        /// A bound was malformed or the bounds were inverted; `path` names
        /// the offending argument.
        case invalid(path: String, message: String)
    }

    /// Wire names. Both are stripped at the door on every call.
    static let startKey = "start_date"
    static let endKey = "end_date"

    /// The window for the current call: nil when none was given; throws
    /// `invalid_argument` when a bound was malformed or inverted.
    static func window() async throws -> Window? {
        switch await call?.state ?? .absent {
        case .absent: return nil
        case .window(let window): return window
        case .invalid(let path, let message):
            throw AriaV2InvalidArgument(path: path, message: message).jsonRPCError
        }
    }

    /// The window's frame predicates for the current call, empty when none.
    static func filters() async throws -> [Filter] {
        try await window()?.filters ?? []
    }

    /// ANDs the current call's window into an operation's base filter.
    static func apply(_ filter: Filter) async throws -> Filter {
        try await window()?.apply(to: filter) ?? filter
    }

    /// Parses the two raw argument values into the call state. A date-only
    /// value (`YYYY-MM-DD`) covers its whole UTC day: the start bound is
    /// 00:00:00 and the end bound 23:59:59.999. An instant is taken as given.
    static func parse(start: JSONValue?, end: JSONValue?) -> State {
        if start == nil && end == nil { return .absent }
        let lower: Date?
        switch bound(start, key: startKey, endOfDay: false) {
        case .success(let date): lower = date
        case .failure(let failure): return .invalid(path: failure.path, message: failure.message)
        }
        let upper: Date?
        switch bound(end, key: endKey, endOfDay: true) {
        case .success(let date): upper = date
        case .failure(let failure): return .invalid(path: failure.path, message: failure.message)
        }
        if let lower, let upper, lower > upper {
            return .invalid(path: startKey, message: "start_date must not be after end_date.")
        }
        return .window(Window(start: lower, end: upper))
    }

    private struct BoundFailure: Error { let path: String; let message: String }

    private static func bound(_ raw: JSONValue?, key: String, endOfDay: Bool) -> Result<Date?, BoundFailure> {
        guard let raw else { return .success(nil) }
        guard let text = raw.stringValue, let date = parseBound(text, endOfDay: endOfDay) else {
            return .failure(BoundFailure(
                path: key,
                message: "\(key) must be an ISO-8601 date (YYYY-MM-DD) or instant (YYYY-MM-DDTHH:MM:SSZ)."))
        }
        return .success(date)
    }

    /// A date-only value (`YYYY-MM-DD`) is read as a UTC day boundary;
    /// anything else must be an instant in the accept set
    /// (`AriaV2Instant`), with or without fractional seconds, offset applied.
    /// Spaces and tabs around the value are trimmed.
    static func parseBound(_ text: String, endOfDay: Bool) -> Date? {
        let trimmed = text.trimmingCharacters(in: .whitespaces)
        // Ten Unicode scalars, not grapheme clusters (Swift's `count`), so both
        // ports take the date-only branch for exactly the same strings.
        if trimmed.unicodeScalars.count == 10, !trimmed.contains("T") {
            // The suffix pins the day boundary in UTC; the accept set then
            // refuses a day the month does not have (2020-02-30).
            let suffix = endOfDay ? "T23:59:59.999Z" : "T00:00:00Z"
            return AriaV2Instant.date(trimmed + suffix, fraction: true)
        }
        return AriaV2Instant.date(trimmed, fraction: true)
    }
}
