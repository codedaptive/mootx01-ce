import Foundation
import LocusKit

/// Context handed to `SignalSpec.emit`. Carries the addressing slot
/// (`handle`), the deterministic clock (`now`), and provenance
/// metadata so the closure can build emissions without reaching back
/// into the scheduler's internals.
public struct SignalContext: Sendable {
    public let signalID: SignalID
    public let handle: EstateHandle
    public let now: Date
    public let lastRunAt: Date?

    public init(
        signalID: SignalID,
        handle: EstateHandle,
        now: Date,
        lastRunAt: Date?
    ) {
        self.signalID = signalID
        self.handle = handle
        self.now = now
        self.lastRunAt = lastRunAt
    }
}
