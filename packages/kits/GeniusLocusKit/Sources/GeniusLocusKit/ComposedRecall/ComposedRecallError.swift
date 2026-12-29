/// A composed-recall operator refused its input.
public enum ComposedRecallError: Error, Sendable, Equatable {
    /// A threshold op named a score column at least one unit does not carry
    /// (the signal was not read, or its source is not registered).
    case absentColumn(signal: ScoreSignal)
    /// A `timeWindow` op ran with no `asOf`.
    case timeWindowWithoutAsOf
}
