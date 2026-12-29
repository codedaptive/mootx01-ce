// PairingProposal.swift
//
// PairingProposal: the proposer's side of the pairing handshake (paper
// section 9.2). FederationStateActor builds, signs and verifies it during
// pairing; proposalSigningBytes(_:) gives the bytes that are signed.

import Foundation

public struct PairingProposal: Sendable, Codable {
    public let proposerPublicKey: Data
    public let proposedFamily: HyperplaneFamilySpec
    public let nonce: Data

    public init(proposerPublicKey: Data, proposedFamily: HyperplaneFamilySpec, nonce: Data) {
        self.proposerPublicKey = proposerPublicKey
        self.proposedFamily = proposedFamily
        self.nonce = nonce
    }
}
