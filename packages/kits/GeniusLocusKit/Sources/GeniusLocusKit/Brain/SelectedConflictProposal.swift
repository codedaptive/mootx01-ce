import Foundation
import LocusKit

/// A selected candidate's identities and fresh-drawer digests, with no copied
/// memory body. ARIA passes this through unchanged; LocusKit re-reads both
/// endpoints and verifies the digests before filing under the replay identity.
public struct SelectedConflictProposal: Sendable, Equatable {
    public let sourceDrawerID: String
    public let targetDrawerID: String
    public let pairKey: String
    public let tier: UInt8
    public let renewalIdentity: String
    public let label: String
    public let replayIdentity: String
    public let sourceDigest: String
    public let evidenceDigest: String

    /// Retain one selected proposal's endpoint, renewal and replay identities
    /// with the digests that bind its fresh stored material.
    public init(sourceDrawerID: String, targetDrawerID: String, pairKey: String,
                tier: UInt8, renewalIdentity: String, label: String, replayIdentity: String,
                sourceDigest: String, evidenceDigest: String) {
        self.sourceDrawerID = sourceDrawerID
        self.targetDrawerID = targetDrawerID
        self.pairKey = pairKey
        self.tier = tier
        self.renewalIdentity = renewalIdentity
        self.label = label
        self.replayIdentity = replayIdentity
        self.sourceDigest = sourceDigest
        self.evidenceDigest = evidenceDigest
    }
}
