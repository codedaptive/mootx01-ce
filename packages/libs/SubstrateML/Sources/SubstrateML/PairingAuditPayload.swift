// PairingAuditPayload.swift
//
// Part of the federation pairing handshake; the overview is in PairingHandshake.swift.

import Foundation
import SubstrateTypes

/// Audit event recording a pairing or unpairing mutation.
///
/// The substrate appends this to the G-Set audit log so the pairing is
/// reconstructible.
///
/// `peerEstate` is stored as a UUID; its 16-byte storage is the wire form.
/// The `row_id_uuid` helpers in SubstrateTypes handle UUID ↔ u128 on the wire.
public struct PairingAuditPayload: Sendable, Equatable {
    /// "pair" | "unpair".
    public let mutationKind: String
    /// Peer estate identifier, stored as a UUID (16 bytes).
    public let peerEstate: UUID
    public let federationCase: FederationCase
    public let sharedFamilyHash: UInt64
    public let hlc: HLC

    public init(mutationKind: String, peerEstate: UUID,
                federationCase: FederationCase,
                sharedFamilyHash: UInt64, hlc: HLC) {
        self.mutationKind = mutationKind
        self.peerEstate = peerEstate
        self.federationCase = federationCase
        self.sharedFamilyHash = sharedFamilyHash
        self.hlc = hlc
    }
}
