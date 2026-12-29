import Foundation

// MARK: - ReviewDashboardState

/// CONTRACT-04: Dashboard view of all three review modes, as the daemon
/// supplies it. Models render this; they never derive availability themselves.
public struct ReviewDashboardState: Sendable, Equatable {
    /// Daemon-supplied status per mode.
    public let modeStates: [ReviewSessionKind: ReviewModeStatus]

    public init(modeStates: [ReviewSessionKind: ReviewModeStatus]) {
        self.modeStates = modeStates
    }

    /// Ordered entries for deterministic view iteration (declaration order).
    public var orderedModes: [(kind: ReviewSessionKind, status: ReviewModeStatus)] {
        ReviewSessionKind.allCases.compactMap { kind in
            modeStates[kind].map { (kind, $0) }
        }
    }
}
