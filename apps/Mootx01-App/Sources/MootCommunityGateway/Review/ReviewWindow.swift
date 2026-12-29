import Foundation

// MARK: - ReviewWindow

/// The closed span a review covers, `start...end`.
public struct ReviewWindow: Codable, Sendable, Equatable {
    public let start: Date
    public let end: Date

    public init(start: Date, end: Date) {
        self.start = start
        self.end = end
    }

    /// The whole estate up to `end` — what the dashboard reads. `Date.distantPast`
    /// rather than an optional start so consumers never branch on nil, and so
    /// `contains` works uniformly for every kind of review.
    public static func unbounded(endingAt end: Date) -> ReviewWindow {
        ReviewWindow(start: .distantPast, end: end)
    }

    /// Inclusive on both ends: an item filed exactly at a boundary belongs to the
    /// window. Adjacent windows (yesterday's end-of-day, today's morning) can
    /// therefore both claim a boundary item — deliberate, since a review is a
    /// reading surface, not a partition of the estate.
    public func contains(_ date: Date) -> Bool {
        date >= start && date <= end
    }

    /// Span in seconds. `Date.distantPast`-anchored windows return a huge but
    /// finite value; callers that care use `kind == .dashboard` instead.
    public var duration: TimeInterval { end.timeIntervalSince(start) }
}
