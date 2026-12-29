/// The stats store ledger versions before and after an admitted upgrade.
public struct StatsStoreUpgrade: Sendable, Equatable {
    /// The initial version, or zero when unstamped.
    public let fromVersion: Int
    /// The final version, unchanged when no upgrade ran.
    public let toVersion: Int

    /// Records the observed version transition.
    public init(fromVersion: Int, toVersion: Int) {
        self.fromVersion = fromVersion
        self.toVersion = toVersion
    }
}
