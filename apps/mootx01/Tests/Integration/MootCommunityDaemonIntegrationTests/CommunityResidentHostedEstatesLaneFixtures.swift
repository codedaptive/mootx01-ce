// CommunityResidentHostedEstatesLaneFixtures.swift
//
// The fixed test root and instance, the session shape, the hosted-estates request body,
// and the handshake the first-party lane is authenticated with.
// Shared by the CommunityResidentHostedEstatesTests files.

#if canImport(Security)
import Testing
import Foundation
#if canImport(Darwin)
import Darwin
#endif
import GeniusLocusKit
import AriaResident
import MootDaemonProvider
@testable import AriaMCP
@testable import MootCommunityDaemon
import ServingLib

// MARK: - Fixed values

/// Installation root the test lane is keyed on. Test-only; never production.
let hostedTestRoot: [UInt8] = (0..<32).map { UInt8($0) }

/// Instance identity of the test resident. Test-only.
let hostedInstanceID = UUID(uuidString: "A1B00000-0000-0000-0000-000000000011")!

/// Session identifier and key from a completed handshake.
typealias HostedSession = (sessionIdentifier: [UInt8], sessionKey: [UInt8])

func hostedBody(id: Int) -> String {
    #"{"jsonrpc":"2.0","id":\#(id),"method":"\#(ServingProfile.mootx01.hostedEstatesMethod)"}"#
}

func handshake(
    _ auth: FirstPartyAuthServer,
    descriptor: FirstPartyDescriptor
) async throws -> HostedSession {
    let clientNonce = [UInt8](repeating: 0xC1, count: 32)
    let issued = try await auth.challenge(clientNonce: clientNonce, descriptorDigest: descriptor.digest(profile: .mootx01))
    let transcript = FirstPartyAuthProtocol.sessionTranscript(
        descriptorDigest: descriptor.digest(profile: .mootx01),
        providerIdentifier: descriptor.providerIdentifier,
        serviceIdentifier: descriptor.serviceIdentifier,
        endpoint: descriptor.endpoint,
        instanceIdentifier: descriptor.instanceIdentifier,
        estateIdentifier: descriptor.estateIdentifier,
        binaryVersion: descriptor.binaryVersion,
        descriptorSchemaVersion: descriptor.schemaVersion,
        contractRevision: descriptor.contractRevision,
        mcpProtocolVersion: descriptor.mcpProtocolVersion,
        credentialGeneration: descriptor.credentialGeneration,
        descriptorGeneration: descriptor.descriptorGeneration,
        clientNonce: clientNonce,
        serverNonce: issued.serverNonce,
        sessionIdentifier: issued.sessionIdentifier,
        issuedAt: issued.issuedAt,
        idleExpiry: issued.idleExpiry,
        absoluteExpiry: issued.absoluteExpiry,
        profile: .mootx01
    )
    let authKey = FirstPartyAuthProtocol.authKey(
        installationRoot: hostedTestRoot,
        descriptorDigest: descriptor.digest(profile: .mootx01),
        profile: .mootx01
    )
    #expect(FirstPartyAuthProtocol.constantTimeEquals(
        issued.serverProof,
        FirstPartyAuthProtocol.serverProof(authKey: authKey, transcript: transcript, profile: .mootx01)
    ), "the server proof must verify before the client answers")
    let clientProof = FirstPartyAuthProtocol.clientProof(authKey: authKey, transcript: transcript, profile: .mootx01)
    _ = try await auth.establish(sessionIdentifier: issued.sessionIdentifier, clientProof: clientProof)
    let sessionKey = FirstPartyAuthProtocol.sessionKey(installationRoot: hostedTestRoot, transcript: transcript, profile: .mootx01)
    return (issued.sessionIdentifier, sessionKey)
}
#endif
