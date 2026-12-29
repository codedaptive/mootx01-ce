#if os(macOS)
import Foundation
import os

/// The child's fixed numbers: its breaker, its resends, its slots before the
/// first answer, the signals that count as a crash, and the exchange watchdog.
extension MootAIChild {
    /// Deaths in a row, with no work answered between them (an answered load
    /// does not count: a refusal can strike on the first prediction, after a
    /// load that worked), that open the breaker.
    public static let maximumDeathsInARow = 3
    /// Seconds the breaker stays open after the last death.
    public static let cooldownSeconds: TimeInterval = 300

    /// The product's one OSLog subsystem (`MootProductIdentity.Logging.subsystem`, spelled here because this
    /// kit depends on no library); the child's queue labels start with it too.
    static let subsystem = "com.mootx01.kit"
    static let log = Logger(subsystem: subsystem, category: "ModelRuntimeKit")

    /// Seconds the watchdog waits past the request's deadline for the engine's typed timeout.
    public static let exchangeGraceSeconds: TimeInterval = 10

    /// The watchdog of one exchange, in seconds: the time left to the
    /// request's deadline (`deadline`, Unix milliseconds) plus
    /// `exchangeGraceSeconds`, so the engine's own deadline check answers first
    /// and the child is not killed mid-generation; the flat `fallback` when the
    /// request states no deadline. The time left is capped at a day. Rust twin:
    /// `mootai_child::exchange_timeout`.
    public static func exchangeTimeout(deadline: Int64?, fallback: TimeInterval, now: Date = Date()) -> TimeInterval {
        guard let deadline else { return fallback }
        let left = Double(deadline) / 1000 - now.timeIntervalSince1970
        return min(86_400, max(0, left)) + exchangeGraceSeconds
    }
}
#endif
