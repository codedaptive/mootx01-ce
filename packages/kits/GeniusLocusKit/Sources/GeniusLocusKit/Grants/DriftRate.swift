/// Drift rate for custody mode 3's decay schedule — how fast the xi
/// shares corrupt, which sets the (probabilistic) key lifetime. Consumed
/// by the share provider's decay schedule.
public enum DriftRate: Sendable, Codable, Equatable {
    case slow, moderate, fast
}
