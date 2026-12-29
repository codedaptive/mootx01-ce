import Foundation
import SubstrateTypes
import LocusKit

/// Slots for the `mutate` verb.
///
/// `mutate` updates the row's adjective bitmap per the supplied
/// `MutationKind` (confirm, reject, contest, supersede, revive,
/// accept, correctSensitivity, correctExportability, correctTrust).
/// The substrate writes a bitmap-audit row atomically with the update
/// (cookbook §10.3).
public struct MutateFrame: Sendable {
    /// The drawer to mutate.
    public let rowID: RowID
    /// Which named mutation to apply.
    public let kind: MutationKind
    /// Optional payload string used by several mutation variants as
    /// the audit reason or free-text justification. The LocusKit mutate
    /// implementation passes it as the audit/reason string for
    /// state transitions including reject, contest, resolve, and accept.
    public let payload: String?

    public init(rowID: RowID, kind: MutationKind, payload: String? = nil) {
        self.rowID = rowID
        self.kind = kind
        self.payload = payload
    }
}
