import PersistenceKit

extension ServeResidency {
    /// Configure `ledger` with this posture's budget, resolved against
    /// `physicalMemoryBytes`. `ServeCommand` calls this once per serve start on
    /// `ResidentMemoryLedger.shared`; tests call it on a private ledger.
    ///
    /// - Parameters:
    ///   - ledger: the ledger whose cap is replaced.
    ///   - physicalMemoryBytes: the host's physical memory. Pass
    ///     `ProcessInfo.processInfo.physicalMemory` in production; `0` means
    ///     undetectable, which leaves a fraction-based budget with no cap.
    public func apply(to ledger: ResidentMemoryLedger, physicalMemoryBytes: UInt64) {
        ledger.configure(budget: budget, physicalMemoryBytes: physicalMemoryBytes)
    }
}
