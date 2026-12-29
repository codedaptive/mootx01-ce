import Foundation

/// A unit: consecutive rows the split rule kept together, with one score
/// column per signal read and the index of the unit that explicitly
/// revises it.
public struct ComposedUnit: Sendable, Equatable, Codable {
    /// The unit's rows, in sequence order.
    public var members: [ComposedRow]
    /// The earliest member event time (whole epoch seconds when built by
    /// `init(members:)`).
    public var firstTime: Date
    /// The latest member event time (whole epoch seconds when built by
    /// `init(members:)`).
    public var lastTime: Date
    /// Signal name (`ScoreSignal.rawValue`) to the unit's aggregated score.
    /// One column per signal read; columns are never fused.
    public var scores: [String: Double]
    /// Index, in the unit list `applyRevisions` was given, of the unit that
    /// explicitly revises this one; nil when nothing does.
    public var replacedBy: Int?

    /// Memberwise initializer.
    public init(members: [ComposedRow], firstTime: Date, lastTime: Date,
                scores: [String: Double] = [:], replacedBy: Int? = nil) {
        self.members = members
        self.firstTime = firstTime
        self.lastTime = lastTime
        self.scores = scores
        self.replacedBy = replacedBy
    }

    /// An unscored, unrevised unit over `members`: `firstTime` and
    /// `lastTime` are the least and greatest member event times, floored to
    /// whole epoch seconds toward minus infinity (the epoch for an empty
    /// unit), so a chain-ordered unit whose times are not monotonic still
    /// reports its true span. Flooring matches the Rust unit, which holds
    /// i64 seconds, so a unit body carries the same times from both ports.
    public init(members: [ComposedRow]) {
        let seconds = members.map { ComposedRecallOperators.wholeSeconds($0.eventTime) }
        self.init(members: members,
                  firstTime: Date(timeIntervalSince1970: seconds.min() ?? 0),
                  lastTime: Date(timeIntervalSince1970: seconds.max() ?? 0))
    }
}
