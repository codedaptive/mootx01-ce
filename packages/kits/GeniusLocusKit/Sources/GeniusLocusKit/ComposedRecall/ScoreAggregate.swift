/// How a unit's member values become the unit's score.
public enum ScoreAggregate: String, Sendable, Equatable, Codable {
    /// The greatest member value.
    case max
    /// The sum of member values, in member order.
    case sum
    /// The sum divided by the member count (0 for an empty unit).
    case mean
}
