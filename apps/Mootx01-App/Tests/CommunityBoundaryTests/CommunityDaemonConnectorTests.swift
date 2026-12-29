#if os(macOS)
import AriaMCPWire
import Foundation
@testable import MootCommunityGateway
import Testing

@Suite("Community daemon connector")
struct CommunityDaemonConnectorTests {
    @Test("non-ready outcomes map without exposing a caller or verifying")
    func nonReadyOutcomes() async {
        let cases: [(DaemonReadinessState, CommunityDaemonConnectionState)] = [
            (.unavailable, .unavailable),
            (.superseded, .starting),
            (.incompatible, .incompatible),
            (.authenticationFailed, .authenticationFailed),
            (.handshakeFailed, .handshakeFailed),
            (
                .updateDaemonRequired(
                    found: SemanticVersion(major: 1, minor: 2, patch: 3),
                    minimum: SemanticVersion(major: 2, minor: 4, patch: 6)
                ),
                .updateDaemonRequired(
                    found: SemanticVersion(major: 1, minor: 2, patch: 3),
                    minimum: SemanticVersion(major: 2, minor: 4, patch: 6)
                )
            ),
            (
                .updateAppRequired(
                    found: SemanticVersion(major: 7, minor: 8, patch: 9),
                    maximumExclusive: SemanticVersion(major: 4, minor: 5, patch: 6)
                ),
                .updateAppRequired(
                    found: SemanticVersion(major: 7, minor: 8, patch: 9),
                    maximumExclusive: SemanticVersion(major: 4, minor: 5, patch: 6)
                )
            ),
        ]
        for (readiness, expected) in cases {
            let verifier = ConnectorVerifier(verdict: .accepted)
            let connector = makeConnector(readiness: readiness, caller: ConnectorCaller(), verifier: verifier)
            let connection = await connector.connect()
            #expect(connection.state == expected)
            #expect(connection.caller == nil)
            #expect(await verifier.calls.isEmpty)
        }
    }

    @Test("ready without a caller fails before verification")
    func missingReadyCaller() async throws {
        let verifier = ConnectorVerifier(verdict: .accepted)
        let connector = makeConnector(readiness: .ready(try descriptor()), caller: nil, verifier: verifier)
        let connection = await connector.connect()
        #expect(connection.state == .handshakeFailed)
        #expect(connection.caller == nil)
        #expect(await verifier.calls.isEmpty)
    }

    @Test("accepted contract publishes the descriptor identity and injected caller")
    func acceptedContract() async throws {
        let caller = ConnectorCaller()
        let verifier = ConnectorVerifier(verdict: .accepted)
        let connector = makeConnector(readiness: .ready(try descriptor()), caller: caller, verifier: verifier)
        let connection = await connector.connect()
        #expect(connection.state == .ready(.daemon(
            estate: try #require(UUID(uuidString: "BBBBBBBB-BBBB-4BBB-8BBB-BBBBBBBBBBBB")),
            service: "test.daemon.service"
        )))
        #expect(connection.caller === caller)
        let calls = await verifier.calls
        #expect(calls.count == 1)
        let call = try #require(calls.first)
        #expect(call.caller === caller)
        #expect(call.descriptor.instanceIdentifier == UUID(uuidString: "AAAAAAAA-AAAA-4AAA-8AAA-AAAAAAAAAAAA"))
        #expect(call.descriptor.estateIdentifier == UUID(uuidString: "BBBBBBBB-BBBB-4BBB-8BBB-BBBBBBBBBBBB"))
    }

    @Test("incompatible contract withholds the caller")
    func incompatibleContract() async throws {
        let verifier = ConnectorVerifier(verdict: .incompatible)
        let connector = makeConnector(readiness: .ready(try descriptor()), caller: ConnectorCaller(), verifier: verifier)
        let connection = await connector.connect()
        #expect(connection.state == .incompatible)
        #expect(connection.caller == nil)
    }

    @Test("failed verification becomes a handshake failure")
    func failedContract() async throws {
        let verifier = ConnectorVerifier(verdict: .failed)
        let connector = makeConnector(readiness: .ready(try descriptor()), caller: ConnectorCaller(), verifier: verifier)
        let connection = await connector.connect()
        #expect(connection.state == .handshakeFailed)
        #expect(connection.caller == nil)
    }

    @Test("no contract verifier publishes the ready caller")
    func noVerifier() async throws {
        let caller = ConnectorCaller()
        let connector = makeConnector(readiness: .ready(try descriptor()), caller: caller, verifier: nil)
        let connection = await connector.connect()
        #expect(connection.state == .ready(.daemon(
            estate: try #require(UUID(uuidString: "BBBBBBBB-BBBB-4BBB-8BBB-BBBBBBBBBBBB")),
            service: "test.daemon.service"
        )))
        #expect(connection.caller === caller)
    }

    private func makeConnector(
        readiness: DaemonReadinessState,
        caller: ConnectorCaller?,
        verifier: ConnectorVerifier?
    ) -> CommunityDaemonConnector {
        let verify: (@Sendable (any MootEstateCalling, DaemonDescriptor) async -> CommunityContractIdentity.Verdict)?
        if let verifier {
            verify = { caller, descriptor in await verifier.verify(caller: caller, descriptor: descriptor) }
        } else {
            verify = nil
        }
        return CommunityDaemonConnector(
            connectReadiness: { readiness },
            readyCaller: { caller },
            verifyContract: verify
        )
    }

    private func descriptor() throws -> DaemonDescriptor {
        DaemonDescriptor(
            schemaVersion: 3,
            providerIdentifier: "test.provider",
            serviceIdentifier: "test.daemon.service",
            instanceIdentifier: try #require(UUID(uuidString: "AAAAAAAA-AAAA-4AAA-8AAA-AAAAAAAAAAAA")),
            estateIdentifier: try #require(UUID(uuidString: "BBBBBBBB-BBBB-4BBB-8BBB-BBBBBBBBBBBB")),
            binaryVersion: "1.2.3",
            contractRevision: 1,
            mcpProtocolVersion: DaemonContract.mcpProtocolVersion,
            endpoint: try #require(URL(string: "http://127.0.0.1:4567")),
            capabilities: [.authenticatedFirstParty],
            authProtocol: "test-auth",
            authKeyIdentifier: "test-key",
            publishedAt: 1,
            credentialGeneration: 7,
            descriptorGeneration: 11,
            descriptorMAC: [UInt8](repeating: 0xA5, count: 32)
        )
    }
}

#endif
