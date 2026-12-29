// FirstPartyHTTPLaneTests: the stable provider sees each verified session's own caller,
// and nothing from a cross-estate, invalid-MAC or replayed request.

import Testing
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitSQLite
import ServingLib
@_spi(FirstPartyTestRoot) @testable import AriaMCP

extension FirstPartyHTTPLaneTests {

    // MARK: Armed lane: verified sessions

    @Test("real provider rejects a verified cross-estate caller before a capture mutates")
    func crossEstateRealProviderRefusesBeforeMutation() async throws {
        let directory = ScratchDirectory.active.appendingPathComponent("FirstPartyProviderCrossEstate-\(UUID().uuidString)", isDirectory: true)
        try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: directory) }
        let url = directory.appendingPathComponent("estate.sqlite")
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "aria-mcp-stable-provider-cross-estate")
        let storage = try SQLiteStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .sqlite(url: url, busyTimeout: 5.0)))
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: Self.fixtureCaptureInstant)
        let handle = try await kit.open(storage: storage, owner: owner, identityKeyStore: InMemoryEstateIdentityKeyStore(), now: Self.fixtureCaptureInstant)
        defer { Task { try? await kit.close(handle) } }
        var foreignEstate = UUID(); while foreignEstate == handle.estateUUID { foreignEstate = UUID() }
        let auth = FirstPartyAuthServer(testRoot: Vectors.fixedRoot, descriptor: signedDescriptor(for: foreignEstate), serverName: "ARIA_MCP", now: { 1_766_000_000 }, randomBytes: { Array(repeating: 9, count: $0) })
        let provider = FirstPartyProviderExecutor()
        await provider.installFirstPartyProviderExecutorContext(FixedEstateExecutorContext(kit: kit, handle: handle))
        let (port, stop) = try startServing(makeProviderDispatcher(provider), firstPartyAuth: auth)
        defer { stop() }
        let descriptor = signedDescriptor(for: foreignEstate)
        let session = try await ServerFixtures.handshake(auth, descriptor: descriptor)
        let bytesBefore = try sqliteBytes(url)
        let response = authenticatedRequest(port: port, session: session, sequence: 1,
            body: #"{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"moot_file_memory","first_party_provider":\#(stableProviderCompatibilityJSON()),"arguments":{"content":"foreign estate mutation","subject":"must refuse","location":"cross estate"}}}"#)
        #expect(response?.contains("estate_unavailable") == true)
        #expect(try sqliteBytes(url) == bytesBefore)
    }

    @Test("each verified HTTP session reaches a stable provider with its own bound caller context")
    func stableProviderReceivesDistinctVerifiedSessionContexts() async throws {
        let descriptor = ServerFixtures.signedDescriptor()
        let clock = ManualClock()
        let counter = RandomCounter()
        let auth = FirstPartyAuthServer(testRoot: Vectors.fixedRoot, descriptor: descriptor,
                                        serverName: "ARIA_MCP", now: { clock.seconds }, randomBytes: { counter.next($0) })
        let provider = FirstPartyHTTPProvider()
        let (port, stop) = try startServing(makeProviderDispatcher(provider, recallPolicyAuthority: FixedFirstPartyRecallPolicyAuthority()), firstPartyAuth: auth)
        defer { stop() }
        for requestID in [1, 2] {
            let session = try await ServerFixtures.handshake(auth, descriptor: descriptor)
            let body = #"{"jsonrpc":"2.0","id":\#(requestID),"method":"tools/call","params":{"name":"stable.first_party.http","first_party_provider":\#(stableProviderCompatibilityJSON()),"arguments":{}}}"#
            let response = authenticatedRequest(port: port, session: session, sequence: 1, body: body)
            #expect(statusLine(response).contains("200"))
            #expect(response?.contains("stable-first-party-http") == true)
        }
        let contexts = await provider.contexts
        #expect(contexts.count == 2)
        #expect(contexts[0].sessionIdentifier != contexts[1].sessionIdentifier)
        #expect(contexts.allSatisfy { $0.sequence == 1 })
        #expect(contexts.allSatisfy { $0.estateIdentifier == descriptor.estateIdentifier })
        #expect(contexts.allSatisfy { $0.instanceIdentifier == descriptor.instanceIdentifier })
        #expect(contexts.allSatisfy { $0.recallPolicy.maximumSensitivity == .restricted && $0.recallPolicy.exportability == .exportableOnly })
    }

    @Test("an authenticated session restriction is daemon-owned and does not narrow the owner session")
    func authenticatedSessionRestrictionBindsProviderAuthority() async throws {
        let descriptor = ServerFixtures.signedDescriptor()
        let clock = ManualClock()
        let counter = RandomCounter()
        let auth = FirstPartyAuthServer(testRoot: Vectors.fixedRoot, descriptor: descriptor,
                                        serverName: "ARIA_MCP", now: { clock.seconds }, randomBytes: { counter.next($0) })
        let provider = FirstPartyHTTPProvider()
        let (port, stop) = try startServing(makeProviderDispatcher(provider), firstPartyAuth: auth)
        defer { stop() }
        let lanSession = try await ServerFixtures.handshake(auth, descriptor: descriptor)
        let restricted = authenticatedRequest(port: port, session: lanSession, sequence: 1,
                                              body: #"{"jsonrpc":"2.0","id":1,"method":"mootx01/session/restrict-recall-to-exportable"}"#)
        #expect(restricted?.contains("\"restricted\":true") == true)
        let lanRead = authenticatedRequest(port: port, session: lanSession, sequence: 2,
                                           body: #"{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"stable.first_party.http","first_party_provider":\#(stableProviderCompatibilityJSON()),"arguments":{}}}"#)
        #expect(lanRead?.contains("stable-first-party-http") == true)
        let ownerSession = try await ServerFixtures.handshake(auth, descriptor: descriptor)
        let ownerRead = authenticatedRequest(port: port, session: ownerSession, sequence: 1,
                                             body: #"{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"stable.first_party.http","first_party_provider":\#(stableProviderCompatibilityJSON()),"arguments":{}}}"#)
        #expect(ownerRead?.contains("stable-first-party-http") == true)
        let contexts = await provider.contexts
        #expect(contexts.count == 2)
        #expect(contexts[0].recallPolicy.exportability == .exportableOnly)
        #expect(contexts[1].recallPolicy == .noGrant)
    }

    @Test("stable provider is untouched by invalid MAC and replayed authenticated requests")
    func stableProviderRejectsInvalidAndReplayedRequestsBeforeDispatch() async throws {
        let descriptor = ServerFixtures.signedDescriptor()
        let clock = ManualClock()
        let counter = RandomCounter()
        let auth = FirstPartyAuthServer(testRoot: Vectors.fixedRoot, descriptor: descriptor,
                                        serverName: "ARIA_MCP", now: { clock.seconds }, randomBytes: { counter.next($0) })
        let provider = FirstPartyHTTPProvider()
        let (port, stop) = try startServing(makeProviderDispatcher(provider), firstPartyAuth: auth)
        defer { stop() }
        let session = try await ServerFixtures.handshake(auth, descriptor: descriptor)
        let body = #"{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"stable.first_party.http","first_party_provider":\#(stableProviderCompatibilityJSON()),"arguments":{}}}"#
        let validMAC = FirstPartyAuthProtocol.requestMAC(sessionKey: session.sessionKey, sessionIdentifier: session.sessionIdentifier,
                                                          sequence: 1, method: "POST", path: "/mcp/first-party", contentType: "application/json", body: Data(body.utf8), profile: .mootx01)
        let invalid = send(port: port, raw: rawRequest(target: "/mcp/first-party", headers: [
            ("Content-Type", "application/json"), ("Authorization", "Mootx01Session " + FirstPartyAuthProtocol.base64URLEncode(session.sessionIdentifier)),
            ("Mootx01-Sequence", "1"), ("Mootx01-Request-MAC", FirstPartyAuthProtocol.base64URLEncode([UInt8](repeating: 0, count: validMAC.count))),
        ], body: body))
        #expect(statusLine(invalid).contains("401"))
        #expect(await provider.contexts.isEmpty)
        let valid = send(port: port, raw: rawRequest(target: "/mcp/first-party", headers: [
            ("Content-Type", "application/json"), ("Authorization", "Mootx01Session " + FirstPartyAuthProtocol.base64URLEncode(session.sessionIdentifier)),
            ("Mootx01-Sequence", "1"), ("Mootx01-Request-MAC", FirstPartyAuthProtocol.base64URLEncode(validMAC)),
        ], body: body))
        #expect(statusLine(valid).contains("200"))
        #expect(await provider.contexts.count == 1)
        let replay = send(port: port, raw: rawRequest(target: "/mcp/first-party", headers: [
            ("Content-Type", "application/json"), ("Authorization", "Mootx01Session " + FirstPartyAuthProtocol.base64URLEncode(session.sessionIdentifier)),
            ("Mootx01-Sequence", "1"), ("Mootx01-Request-MAC", FirstPartyAuthProtocol.base64URLEncode(validMAC)),
        ], body: body))
        #expect(statusLine(replay).contains("409"))
        #expect(await provider.contexts.count == 1)
    }
}
