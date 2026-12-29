// The v2 memory-operation context: caller identity, clock, ceilings and usage ledger.

import Foundation
import CognitionKit
import ContextDistillLib
import GeniusLocusKit
import LocusKit
import AriaMCPWire

/// The v2 memory-operation context is deliberately explicit.  ARIA owns the
/// caller identity, clock, sensitivity ceiling, and usage ledger; the estate
/// backend owns durable capture and retrieval.  This keeps the v2 surface from
/// borrowing mutable state from `ToolDispatcher` or reparsing a legacy reply.
/// `callerID` and `serverIdentity` name the caller for audit and usage rows;
/// neither makes it the user. Only `trustedUser` does.
public struct AriaV2MemoryOperationContext: Sendable {
    public let estateID: UUID
    public let callerID: String
    public let serverIdentity: String
    public let now: @Sendable () -> Date
    public let maximumSensitivity: AdjectiveSensitivity
    /// First-party policy may narrow every read to material explicitly marked
    /// exportable. This is additive to the sensitivity ceiling.
    public let exportableOnly: Bool
    public let recallOrigin: RecallOrigin
    public let usageLedger: any AriaV2MemoryUsageLedger
    /// The un-collapsed sensitivity-grant ceiling, `nil` when no grant is
    /// live. `maximumSensitivity` above is the value ALREADY collapsed to
    /// `.elevated` when no grant is live (`sensitivityGrant ?? .elevated` at
    /// the ToolDispatch construction site), so it cannot distinguish "no
    /// grant" from "a grant that ceilings at elevated" — which is exactly
    /// the distinction the sensitivity-read-under-grant audit needs to know
    /// whether a restricted/secret row's admission depended on a live
    /// grant. Carrying the Optional here (rather than a derived Bool) keeps
    /// that distinction. Defaults to `nil`.
    public let grantCeiling: AdjectiveSensitivity?
    /// The id of the live grant behind `grantCeiling`, written into each
    /// read-under-grant audit row and its failure line; `nil` when no grant
    /// is live or the caller has no id for it. Defaults to `nil`.
    public let grantID: UUID?
    /// The user's authority, `nil` unless the context was made with
    /// `actingAsTrustedUser(_:)`. Internal, so no public reader can lift it out
    /// and no public initializer sets it.
    let trustedUser: AriaV2TrustedUser?

    public init(
        estateID: UUID,
        callerID: String,
        serverIdentity: String,
        now: @escaping @Sendable () -> Date = { Date() },
        maximumSensitivity: AdjectiveSensitivity = .elevated,
        exportableOnly: Bool = false,
        recallOrigin: RecallOrigin = .external,
        usageLedger: any AriaV2MemoryUsageLedger = AriaV2NoopMemoryUsageLedger(),
        grantCeiling: AdjectiveSensitivity? = nil,
        grantID: UUID? = nil
    ) {
        self.estateID = estateID
        self.callerID = callerID
        self.serverIdentity = serverIdentity
        self.now = now
        self.maximumSensitivity = maximumSensitivity
        self.exportableOnly = exportableOnly
        self.recallOrigin = recallOrigin
        self.usageLedger = usageLedger
        self.grantCeiling = grantCeiling
        self.grantID = grantID
        trustedUser = nil
    }
}
