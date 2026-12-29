import Foundation

/// The candidate-grab arm (ruling Q1, 2026-08-19).
public enum TemporalGrab: String, Sendable {
    /// The lexical coarse grab only: the window re-orders or filters what the
    /// hybrid lanes surfaced.
    case pool
    /// The lexical grab UNIONED with a date-indexed store fetch: drawers whose
    /// eventTime falls inside the (max-padded) window join the pool even when
    /// no lexical lane surfaced them.
    case dated
}
