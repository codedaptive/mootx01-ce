// FirstPartyAuthServerTests.swift: the first-party server lane suite and its shared fixtures (signed descriptor, server factory, handshake).
import Testing
import Foundation
import CryptoKit
@testable import AriaMCP
import AriaMCPTestSupport
import ServingLib
import SubstrateKernel

// MARK: - Server lane — handshake, middleware, bounded state
//
// `FirstPartyAuthProtocolTests` tests the algebra. This suite tests the lane: what the
// daemon accepts, what it refuses, and — the property most of these cases exist
// for — what it refuses WITHOUT changing state.

@Suite("First-party auth server — handshake and middleware")
struct FirstPartyAuthServerTests {

    static let serverName = "ARIA_MCP"

    /// A descriptor whose MAC is genuine under the fixed test root.
    static func signedDescriptor(descriptorGeneration: UInt64 = 1) -> FirstPartyDescriptor {
        var descriptor = FirstPartyVectorFixture.vectorDescriptor(mac: [])
        descriptor.descriptorGeneration = descriptorGeneration
        descriptor.descriptorMAC = GrantHKDF.hmac(
            key: FirstPartyAuthProtocol.descriptorKey(installationRoot: FirstPartyVectorFixture.fixedRoot, profile: .mootx01),
            data: descriptor.macInput(profile: .mootx01)
        )
        return descriptor
    }

    /// A server with a controllable clock and a counter-driven "randomness"
    /// source, so nonces and session identifiers are reproducible and expiry is
    /// exercisable. Real randomness would make replay and capacity tests
    /// untestable rather than more secure.
    static func makeServer(
        provider: any FirstPartyRootProviding = FixedFirstPartyRootProvider(root: FirstPartyVectorFixture.fixedRoot),
        descriptor: FirstPartyDescriptor? = nil,
        clock: ManualClock = ManualClock()
    ) -> (FirstPartyAuthServer, ManualClock) {
        let counter = RandomCounter()
        let server = FirstPartyAuthServer(
            rootProvider: provider,
            descriptor: descriptor ?? signedDescriptor(),
            serverName: serverName,
            now: { clock.seconds },
            randomBytes: { count in counter.next(count) }
        )
        return (server, clock)
    }

    /// Drive a complete handshake and return the session identifier and key.
    static func handshake(
        _ server: FirstPartyAuthServer,
        descriptor: FirstPartyDescriptor
    ) async throws -> (sessionIdentifier: [UInt8], sessionKey: [UInt8]) {
        let clientNonce = [UInt8](repeating: 0xC1, count: 32)
        let issued = try await server.challenge(
            clientNonce: clientNonce, descriptorDigest: descriptor.digest(profile: .mootx01)
        )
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
            installationRoot: FirstPartyVectorFixture.fixedRoot, descriptorDigest: descriptor.digest(profile: .mootx01),
            profile: .mootx01
        )
        // The client checks the server proof before answering.
        #expect(FirstPartyAuthProtocol.constantTimeEquals(
            issued.serverProof,
            FirstPartyAuthProtocol.serverProof(authKey: authKey, transcript: transcript, profile: .mootx01)
        ))
        let clientProof = FirstPartyAuthProtocol.clientProof(authKey: authKey, transcript: transcript, profile: .mootx01)
        let established = try await server.establish(
            sessionIdentifier: issued.sessionIdentifier, clientProof: clientProof
        )
        let sessionKey = FirstPartyAuthProtocol.sessionKey(
            installationRoot: FirstPartyVectorFixture.fixedRoot, transcript: transcript,
            profile: .mootx01
        )
        #expect(FirstPartyAuthProtocol.constantTimeEquals(
            established,
            FirstPartyAuthProtocol.establishmentProof(sessionKey: sessionKey, transcript: transcript, profile: .mootx01)
        ))
        return (issued.sessionIdentifier, sessionKey)
    }
}
