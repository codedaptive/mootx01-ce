// PairingRecord.swift
//
// Part of the federation pairing handshake; the overview is in PairingHandshake.swift.

import Foundation
import SubstrateTypes

public struct PairingRecord: Sendable, Equatable {
    public let peerEstate: UUID
    public let federationCase: FederationCase
    /// H_shared_<case>_<peer_uuid_short>, with lowercase hex of the peer UUID's first 4 bytes.
    public let sharedFamilyKey: String
    public let pairedAt: HLC
    public var dissolvedAt: HLC?
    public var lastSyncAt: HLC

    public var isActive: Bool { return dissolvedAt == nil }

    public init(peerEstate: UUID, federationCase: FederationCase,
                sharedFamilyKey: String, pairedAt: HLC,
                dissolvedAt: HLC? = nil, lastSyncAt: HLC) {
        self.peerEstate = peerEstate
        self.federationCase = federationCase
        self.sharedFamilyKey = sharedFamilyKey
        self.pairedAt = pairedAt
        self.dissolvedAt = dissolvedAt
        self.lastSyncAt = lastSyncAt
    }
}
