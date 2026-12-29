// PairingAcceptance.swift
//
// PairingAcceptance: the accepter's answer in the pairing handshake (paper
// section 9.2). FederationStateActor builds, signs and verifies it during
// pairing.

import Foundation

public struct PairingAcceptance: Sendable, Codable {
    public let accepterPublicKey: Data
    public let acceptedFamily: HyperplaneFamilySpec
    public let signatureOfProposal: Data

    public init(accepterPublicKey: Data, acceptedFamily: HyperplaneFamilySpec, signatureOfProposal: Data) {
        self.accepterPublicKey = accepterPublicKey
        self.acceptedFamily = acceptedFamily
        self.signatureOfProposal = signatureOfProposal
    }
}
