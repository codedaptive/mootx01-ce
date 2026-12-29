import Foundation

public struct MootAIChildLimits: Sendable, Equatable {
    /// Seconds with no request in flight before the child exits: its memory
    /// returns, and a model started GPU-first is tried on the Neural Engine
    /// again at the next start (default 120).
    public let idleSeconds: TimeInterval
    /// Answers after which the child is recycled: once its requests in flight
    /// have answered it exits and the next request starts a fresh one. Core AI
    /// does not return an unloaded engine's memory to the process (six
    /// load-run-unload cycles grew 129 MiB to 4,457 MiB), so a long-running
    /// child is replaced rather than trusted to shrink (default 256).
    public let maximumRequests: Int

    /// Limits with the given values; any value that is not positive takes its default.
    public init(idleSeconds: TimeInterval = 120, maximumRequests: Int = 256) {
        self.idleSeconds = idleSeconds > 0 ? idleSeconds : 120
        self.maximumRequests = maximumRequests > 0 ? maximumRequests : 256
    }

    /// The defaults.
    public static let standard = MootAIChildLimits()
}
