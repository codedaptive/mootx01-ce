import Foundation
import LocusKit

/// Concurrency policy from architecture spec §7.8.5. The scheduler
/// dispatches a single serial lane per estate, so the only behavioural
/// difference is whether repeated fires of the same signal coalesce.
/// `single` is the production default; `bounded` is accepted but treated
/// as `single` and surfaced as such in diagnostics.
public enum ConcurrencyPolicy: Sendable, Equatable, Codable {
    case single
    case bounded(maxInstances: Int)
}
