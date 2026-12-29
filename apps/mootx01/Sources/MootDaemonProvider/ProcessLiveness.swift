/// Liveness of a claim's process, as verified by the process authority.
public enum ProcessLiveness: String, Sendable, Equatable {
    case live
    case exited
}
