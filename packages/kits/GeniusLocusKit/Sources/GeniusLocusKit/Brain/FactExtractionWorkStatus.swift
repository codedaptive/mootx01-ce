import FactExtractionKit
import Foundation
import LocusKit
import PersistenceKit
import QueueKit
import SubstrateTypes

public struct FactExtractionWorkStatus: Sendable {
    public var selectedDeviceID: String? = nil
    public var workerReason: String? = nil
    public var runnable = 0
    public var waitingResource = 0
    public var deferred = 0
    public var disabled = 0
    public var inFlight = 0
    public var partial = 0
    public var retrying = 0
    public var blocked = 0
    public var rejected = 0
    public var notApplicable = 0
    public var completedEmpty = 0
    public var upgradesOwed = 0
    /// Earliest `nextAttemptAt` among sources scheduled for retry (not
    /// blocked-provider), so a settle loop can wait out the backoff instead
    /// of stopping on it. Nil when nothing is scheduled.
    public var nextRetryAt: Date? = nil
    // False when no extractor is registered for the estate; the detail
    // prepends the explanation so an operator reading moot_drain_status with
    // 54,000 pending rows sees "no extractor registered" ahead of the counts.
    public var extractorRegistered = true
    /// The reason of the first source the provider blocked (a model that is
    /// not available now, such as one that failed to load on every unit), shown
    /// in `detail`; nil when nothing is blocked.
    public var blockedReason: String? = nil
    public var detail: String {
        let worker = selectedDeviceID.map { "worker sample: \($0) (\(workerReason ?? "unknown")); " }
            ?? workerReason.map { "worker: \($0); " } ?? ""
        let counts = "upgrades owed: \(upgradesOwed); " + worker + "ready: \(runnable), deferred: \(deferred), waiting resource: \(waitingResource), disabled: \(disabled), running: \(inFlight), partial: \(partial), retrying: \(retrying), blocked: \(blocked), rejected: \(rejected), not applicable: \(notApplicable), empty: \(completedEmpty)"
            + (blockedReason.map { "; blocked reason: \($0)" } ?? "")
        if !extractorRegistered {
            return "no extractor registered; \(counts)"
        }
        return counts
    }
}
