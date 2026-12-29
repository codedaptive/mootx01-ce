import Foundation
import Synchronization

public final class ForegroundGate: Sendable {
    private struct State {
        var entered = 0
        var lastLeftAt: Date?
    }

    private let state = Mutex(State())

    /// A gate with no foreground call in flight.
    public init() {}

    /// A foreground call starts.
    public func enter() { state.withLock { $0.entered += 1 } }

    /// A foreground call ends.
    public func leave() { state.withLock { $0.entered -= 1 } }

    /// A foreground call ends at `now`; the latest such time is `lastLeftAt`.
    public func leave(now: Date) {
        state.withLock {
            $0.entered -= 1
            $0.lastLeftAt = $0.lastLeftAt.map { max($0, now) } ?? now
        }
    }

    /// When the last clocked foreground call ended; nil before any.
    public var lastLeftAt: Date? { state.withLock { $0.lastLeftAt } }

    /// True while enters exceed leaves.
    public var isBusy: Bool { state.withLock { $0.entered > 0 } }
}
