import Testing
import Foundation
import MootProductIdentity
import ServingLib
import SubstrateKernel
@testable import AriaMCP

enum FirstPartyServerFixtures {

    typealias Vectors = FirstPartyServerFixtures

    // A fixed, non-secret 32-byte root used by every fixture. Test-only: the
    // production root is minted behind the provider lock and never
    // appears in source.
    static let fixedRoot: [UInt8] = (0..<32).map { UInt8($0) }

    static let instanceUUID = UUID(uuidString: "3F2504E0-4F89-11D3-9A0C-0305E82C3301")!
    static let estateUUID = UUID(uuidString: "0A5B9C3D-7E21-4F6A-8B4C-1D2E3F4A5B6C")!

    /// The descriptor every fixture descriptor here derives from.
    static func vectorDescriptor(mac: [UInt8] = []) -> FirstPartyDescriptor {
        FirstPartyDescriptor(
            schemaVersion: 2,
            providerIdentifier: MootProductIdentity.Services.managerLabel,
            serviceIdentifier: MootProductIdentity.Services.daemonLabel,
            endpoint: "http://127.0.0.1:4242/mcp/first-party",
            authProtocol: "hmac-sha256-hkdf-v1",
            authKeyIdentifier: "installation-root-v1",
            publishedAt: 1_766_000_000,
            instanceIdentifier: instanceUUID,
            estateIdentifier: estateUUID,
            binaryVersion: "1.1.0",
            contractRevision: 2,
            mcpProtocolVersion: "2025-11-25",
            capabilities: ["authenticated-first-party", "resident-estate", "tool-surface"],
            credentialGeneration: 1,
            descriptorGeneration: 1,
            descriptorMAC: mac
        )
    }

    static let serverName = "ARIA_MCP"

    /// A descriptor whose MAC is genuine under the fixed test root.
    static func signedDescriptor(descriptorGeneration: UInt64 = 1) -> FirstPartyDescriptor {
        var descriptor = Vectors.vectorDescriptor(mac: [])
        descriptor.descriptorGeneration = descriptorGeneration
        descriptor.descriptorMAC = GrantHKDF.hmac(
            key: FirstPartyAuthProtocol.descriptorKey(installationRoot: Vectors.fixedRoot, profile: .mootx01),
            data: descriptor.macInput(profile: .mootx01)
        )
        return descriptor
    }

    /// A server with a controllable clock and a counter-driven "randomness"
    /// source, so nonces and session identifiers are reproducible and expiry is
    /// exercisable. Real randomness would make replay and capacity tests
    /// untestable rather than more secure.
    static func makeServer(
        provider: any FirstPartyRootProviding = FixedFirstPartyRootProvider(root: Vectors.fixedRoot),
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
            installationRoot: Vectors.fixedRoot, descriptorDigest: descriptor.digest(profile: .mootx01),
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
            installationRoot: Vectors.fixedRoot, transcript: transcript,
            profile: .mootx01
        )
        #expect(FirstPartyAuthProtocol.constantTimeEquals(
            established,
            FirstPartyAuthProtocol.establishmentProof(sessionKey: sessionKey, transcript: transcript, profile: .mootx01)
        ))
        return (issued.sessionIdentifier, sessionKey)
    }
}
