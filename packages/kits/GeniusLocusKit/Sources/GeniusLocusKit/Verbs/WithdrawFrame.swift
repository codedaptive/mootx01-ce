import Foundation
import SubstrateTypes
import LocusKit

// MARK: - GLK-native frames
//
// Verbs whose LocusKit signature is positional (rowID, kind, payload,
// reason, etc.) get a named frame at the GLK boundary so every verb
// reads as "one frame in, one outcome out." This matches the AriaLexiconLib
// "one verb applied to a noun" sentence shape and matches the frame
// shape capture/recall/learn already have in LocusKit.

/// Slots for the `withdraw` verb.
///
/// `withdraw` moves a drawer's `State` axis to `.withdrawn`; the
/// substrate preserves the row for asOf reconstruction (cookbook §10.4).
public struct WithdrawFrame: Sendable, Equatable {
    /// The drawer to withdraw.
    public let rowID: RowID
    /// Optional free-text justification, written verbatim into the
    /// bitmap-audit row's `reason` column at the substrate layer.
    public let reason: String?

    public init(rowID: RowID, reason: String? = nil) {
        self.rowID = rowID
        self.reason = reason
    }
}
