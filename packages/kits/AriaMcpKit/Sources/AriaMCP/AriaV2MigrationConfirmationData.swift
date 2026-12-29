// AriaV2MigrationConfirmationData.swift — the typed migration-confirmation receipt.

import AriaMCPWire
import Foundation

/// This is a lower-engine receipt.  The service retains only its verified
/// cleanup projection; it never substitutes requested branch ids for it.
public struct AriaV2MigrationConfirmationData: Sendable, Equatable {
    /// The promoted winner, or nil when the confirmation only discarded branches.
    public let promotedBranchID: UUID?
    public let discardedBranchIDs: [UUID]
    public let discardOutcomes: [AriaV2DiscardOutcome]
}
