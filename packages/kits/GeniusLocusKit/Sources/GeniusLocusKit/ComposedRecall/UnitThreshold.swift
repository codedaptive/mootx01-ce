/// A membership filter over scored units. Each op keeps a subset and never
/// reorders.
public enum UnitThreshold: Sendable, Equatable, Codable {
    /// Keep units whose `signal` score is at least `value`.
    case floor(signal: ScoreSignal, value: Double)
    /// Keep the `n` units with the highest `signal` score (ties by first
    /// member id ascending, then position).
    case topN(signal: ScoreSignal, n: Int)
    /// Keep units whose `signal` score is at least `fraction` × the best.
    case topBand(signal: ScoreSignal, fraction: Double)
    /// Keep units whose last time is at most `seconds` before `asOf` and
    /// not after it. Refused without an `asOf`.
    case timeWindow(seconds: Int)
    /// Keep the `k` units with the latest last time (ties by first member
    /// id ascending, then position).
    case lastUnits(k: Int)
}
