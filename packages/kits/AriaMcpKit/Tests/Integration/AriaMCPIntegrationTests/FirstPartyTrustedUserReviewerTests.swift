import Foundation
import Testing
import GeniusLocusKit
import LocusKit
import SubstrateTypes
import ServingLib
@testable import AriaMCP

@Suite("First-party trusted user review")
struct FirstPartyTrustedUserReviewerTests {
    private func appLane(_ fixture: FirstPartyReviewerFixture, restricted: Bool = false) -> ARIA_MCPDispatcher {
        fixture.dispatcher.withVerifiedFirstPartyRequest(FirstPartyAuthenticatedRequest(
            sessionIdentifier: Array(repeating: 7, count: FirstPartyAuthProtocol.sessionIdentifierByteCount),
            sequence: 1, body: Data(), restrictsRecallToExportable: restricted), identity: fixture.identity)
    }

    private func arguments(_ id: String, _ verdict: String) -> JSONValue {
        .object(["tunnel_id": .string(id), "verdict": .string(verdict)])
    }

    private func call(_ lane: ARIA_MCPDispatcher, id: String, verdict: String) async throws -> JSONValue {
        let response = try #require(await lane.handle(JSONRPCRequest(id: .integer(1), method: "tools/call", params: .object([
            "name": .string("moot_review_tunnel"), "arguments": arguments(id, verdict),
            "first_party_provider": firstPartyCompatibility,
        ]))))
        guard case .result(let result) = response.payload else {
            throw JSONRPCError(code: JSONRPCErrorCode.internalError, message: "expected tool result")
        }
        return result
    }

    @Test func appAccepts() async throws {
        let f = try await makeFirstPartyReviewerFixture()
        let result = try await call(appLane(f), id: f.tunnelID, verdict: "accept")
        #expect(result.objectValue?["isError"] == .bool(false))
        #expect(try await f.session.kit.getTunnel(in: f.session.handle, id: f.tunnelID)?.lifecycle == .active)
    }

    @Test func ownerInProcessAccepts() async throws {
        let f = try await makeFirstPartyReviewerFixture()
        let provider = await FirstPartyInProcessProvider(estateSession: f.session)
        let result = try await provider.callTool(name: "moot_review_tunnel", arguments: arguments(f.tunnelID, "accept"), compatibility: firstPartyCompatibility)
        #expect(result.objectValue?["isError"] == .bool(false))
        #expect(try await f.session.kit.getTunnel(in: f.session.handle, id: f.tunnelID)?.lifecycle == .active)
    }

    @Test func managerAccepts() async throws {
        let f = try await makeFirstPartyReviewerFixture()
        let result = try await call(firstPartyManagerLane(f), id: f.tunnelID, verdict: "accept")
        #expect(result.objectValue?["isError"] == .bool(false))
        #expect(try await f.session.kit.getTunnel(in: f.session.handle, id: f.tunnelID)?.lifecycle == .active)
    }

    @Test(arguments: [
        FirstPartyRecallPolicy.noGrant,
        FirstPartyRecallPolicy(maximumSensitivity: .normal, exportability: .any),
    ])
    func managerLinksWithFirstPartyIdentity(policy: FirstPartyRecallPolicy) async throws {
        let f = try await makeFirstPartyReviewerFixture(policy: policy)
        let existing = try #require(try await f.session.kit.getTunnel(in: f.session.handle, id: f.tunnelID))
        let sourceID = try #require(existing.sourceDrawerId)
        let targetID = try #require(existing.targetDrawerId)
        let lane = try await firstPartyManagerLane(f)
        let response = try #require(await lane.handle(
            JSONRPCRequest(id: .integer(1), method: "tools/call", params: .object([
                "name": .string("moot_link_memories"),
                "arguments": .object([
                    "from_id": .string(sourceID), "to_id": .string(targetID),
                    "relationship": .string("references"),
                ]),
                "first_party_provider": firstPartyCompatibility,
            ]))))
        guard case .result(let result) = response.payload else {
            throw JSONRPCError(code: JSONRPCErrorCode.internalError, message: "expected tool result")
        }
        #expect(result.objectValue?["isError"] == .bool(false))
        let id = try #require(result.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue?["tunnel_id"]?.stringValue)
        let storedID = try #require(UUID(uuidString: id)).uuidString
        let tunnel = try #require(try await f.session.kit.getTunnel(in: f.session.handle, id: storedID))
        #expect(tunnel.addedBy == "FirstPartyProvider")
        #expect(tunnel.addedBy != "user")
    }

    @Test func appRejectIsVerdictDespiteStandingEndorsement() async throws {
        let f = try await makeFirstPartyReviewerFixture()
        _ = try await f.session.kit.endorseTunnel(in: f.session.handle, tunnelID: f.tunnelID,
            endorserID: "model", tierLens: .lexicalValue, now: Date())
        let result = try await call(appLane(f), id: f.tunnelID, verdict: "reject")
        let data = result.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue
        #expect(result.objectValue?["isError"] == .bool(false))
        // A user verdict confirms with no data (R-370): its withdrawal follows from the
        // decision sent. The text tells it from an agent objection.
        #expect(data == [:])
        #expect(result.objectValue?["content"]?.arrayValue?.first?.objectValue?["text"] == .string("Reviewed tunnel."))
        #expect(try await f.session.kit.getTunnel(in: f.session.handle, id: f.tunnelID)?.lifecycle == .withdrawn)
    }

    @Test func appEndorsesAsUser() async throws {
        let f = try await makeFirstPartyReviewerFixture()
        let result = try await call(appLane(f), id: f.tunnelID, verdict: "endorse")
        #expect(result.objectValue?["isError"] == .bool(false))
        let tunnel = try #require(try await f.session.kit.getTunnel(in: f.session.handle, id: f.tunnelID))
        let ledger = try TunnelReviewLedger.parse(tunnel.ext)
        #expect(ledger.endorsements.map(\.by) == ["user"])
    }

    @Test func agentSessionOnTheSameLaneCannotAccept() async throws {
        let f = try await makeFirstPartyReviewerFixture()
        let tooling = ToolDispatcher(kit: f.session.kit, handle: f.session.handle, serverIdentity: "agent")
        let lane = ARIA_MCPDispatcher(info: .init(name: "ARIA_MCP", version: "1.1.0"), tooling: tooling).publicLane
        let response = try #require(await lane.handle(JSONRPCRequest(id: .integer(1), method: "tools/call", params: .object([
            "name": .string("moot_review_tunnel"),
            "arguments": .object(["tunnel_id": .string(f.tunnelID), "decision": .string("accept")]),
        ]))))
        guard case .result(let result) = response.payload else {
            throw JSONRPCError(code: JSONRPCErrorCode.internalError, message: "expected tool result")
        }
        #expect(result.objectValue?["isError"] == .bool(true))
        #expect(result.objectValue?["structuredContent"]?.objectValue?["error"] == .object([
            "code": .string("invalid_argument"),
            "message": .string("Edge activation is user-only: the authenticated reviewer may use 'endorse' or 'reject'."),
            "retryable": .bool(false),
            "data": .object([
                "code": .string("invalid_argument"), "path": .string("$.decision"),
                "message": .string("Edge activation is user-only: the authenticated reviewer may use 'endorse' or 'reject'."),
                "allowed": .array([.string("endorse"), .string("reject")]),
            ]),
        ]))
        #expect(try await f.session.kit.getTunnel(in: f.session.handle, id: f.tunnelID)?.lifecycle == .proposed)
    }

    @Test func plainLaneOfTheAppDispatcherCannotReview() async throws {
        let f = try await makeFirstPartyReviewerFixture()
        let response = try #require(await f.dispatcher.publicLane.handle(JSONRPCRequest(
            id: .integer(1), method: "tools/call", params: .object([
                "name": .string("moot_review_tunnel"),
                "arguments": arguments(f.tunnelID, "accept"),
                "first_party_provider": firstPartyCompatibility,
            ]))))
        #expect(response == .failure(
            .integer(1), JSONRPCError(code: -32601, message: "Method not found: moot_review_tunnel")
        ))
        let first = try #require(try await f.session.kit.getTunnel(in: f.session.handle, id: f.tunnelID))
        #expect(first.lifecycle == .proposed)

        let second = try await f.session.kit.captureTunnel(f.session.handle, TunnelCaptureFrame(
            sourceWing: LocusKit.defaultWingName, sourceRoom: "review",
            targetWing: LocusKit.defaultWingName, targetRoom: "review",
            label: "second review", addedBy: "test", sourceDrawerId: first.targetDrawerId,
            targetDrawerId: first.sourceDrawerId, kind: .contradicts,
            originClass: .derived, lifecycle: .proposed), now: Date())
        let result = try await call(appLane(f), id: second.id, verdict: "accept")
        #expect(result.objectValue?["isError"] == .bool(false))
        #expect(try await f.session.kit.getTunnel(in: f.session.handle, id: second.id)?.lifecycle == .active)
    }

    @Test func plainDispatcherCannotAccept() async throws {
        let f = try await makeFirstPartyReviewerFixture()
        let response = try #require(await f.dispatcher.handle(JSONRPCRequest(
            id: .integer(1), method: "tools/call", params: .object([
                "name": .string("moot_review_tunnel"),
                "arguments": arguments(f.tunnelID, "accept"),
                "first_party_provider": firstPartyCompatibility,
            ]))))
        guard case .error(let error) = response.payload else {
            Issue.record("plain dispatcher accepted the review request")
            return
        }
        #expect(error.code == JSONRPCErrorCode.methodNotFound)
        #expect(try await f.session.kit.getTunnel(in: f.session.handle, id: f.tunnelID)?.lifecycle == .proposed)
    }

    @Test(arguments: [
        "file_memory.defaults_omitted", "update_memory.default", "withdraw_memory.default",
        "erase_memory.tombstoned", "confirm_memory.default", "move_memory.default",
        "link_memories.proposed_omitted", "review_tunnel.accept", "file_fact.event_time_omitted",
        "retire_fact.default", "review_fact.accept",
    ])
    func providerWriteRepliesAreConfirmationsOnly(_ caseName: String) async throws {
        let url = URL(fileURLWithPath: #filePath).deletingLastPathComponent()
            .appendingPathComponent("../../Conformance/aria_v2_write_confirmation_vectors.json")
        let cases = try #require(JSONValue.parse(Data(contentsOf: url)).objectValue?["cases"]?.arrayValue)
        let vector = try #require(cases.first { $0.objectValue?["case"] == .string(caseName) }?.objectValue)
        let tool = try #require(vector["tool"]?.stringValue)
        var arguments = try #require(vector["arguments"]?.objectValue)
        let f = try await makeFirstPartyReviewerFixture()
        let provider = await FirstPartyInProcessProvider(estateSession: f.session)
        let tunnel = try #require(try await f.session.kit.getTunnel(in: f.session.handle, id: f.tunnelID))
        var memoryID = try #require(tunnel.sourceDrawerId).lowercased()
        let secondID = try #require(tunnel.targetDrawerId).lowercased()
        if tool == "moot_erase_memory" {
            let memory = try await f.session.kit.capture(f.session.handle, CaptureFrame(
                content: "r370 public erase", channel: .actuator, room: "r370-erase",
                latticeAnchor: .udc("000"), addedBy: "test", embeddingModelID: "default",
                exportability: .public_, subject: "r370 erase"), now: Date())
            memoryID = memory.id.lowercased()
        }
        if arguments["memory_id"] != nil { arguments["memory_id"] = .string(memoryID) }
        if arguments["from_id"] != nil { arguments["from_id"] = .string(memoryID) }
        if arguments["to_id"] != nil { arguments["to_id"] = .string(secondID) }
        if arguments["tunnel_id"] != nil { arguments["tunnel_id"] = .string(f.tunnelID.lowercased()) }
        if arguments["fact_id"] != nil {
            let metadata = KGFactExtractionMetadata(
                evidenceQuote: "", evidenceStart: -1, evidenceEnd: -1, evidenceStartUTF8Byte: -1, evidenceEndUTF8Byte: -1,
                sourceDigest: "", extractorProviderID: "test", extractorModelID: "tiny", extractorModelVersion: "1",
                extractionSchemaVersion: "1", searchProjection: "", searchProjectionVersion: "", operationalBitmap: KGFact.provisionalMask)
            let fact = try await f.session.kit.captureKGFact(f.session.handle, id: UUID().uuidString,
                subject: "r370 seed", predicate: "r370 relation", object: "r370 object", extraction: metadata, now: Date())
            arguments["fact_id"] = .string(fact.id.lowercased())
        }
        let result = try await provider.callTool(name: tool, arguments: .object(arguments), compatibility: firstPartyCompatibility)
        #expect(result.objectValue?["isError"] == .bool(false), "\(caseName): \(result)")
        let data = try #require(result.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue)
        let expected = try #require(vector["data"]?.objectValue)
        #expect(Set(data.keys) == Set(expected.keys), "\(caseName): \(data)")
        if let placement = expected["placement"]?.objectValue {
            #expect(Set(data["placement"]?.objectValue?.keys.map { $0 } ?? []) == Set(placement.keys))
        }
        var text = try #require(vector["text"]?.stringValue)
        if let idKey = ["memory_id", "tunnel_id"].first(where: { expected[$0] != nil }),
           let fixtureID = vector["server"]?.objectValue?[idKey]?.stringValue,
           let actualID = data[idKey]?.stringValue {
            text = text.replacingOccurrences(of: fixtureID, with: actualID)
        }
        #expect(result.objectValue?["content"]?.arrayValue?.first?.objectValue?["text"] == .string(text))
        let serialized = try #require(String(data: result.encoded(), encoding: .utf8)).lowercased()
        for key in try #require(vector["no_echo"]?.arrayValue).compactMap(\.stringValue) {
            let sent = try #require(arguments[key]?.stringValue)
            #expect(!serialized.contains(sent.lowercased()), "\(caseName): echoed \(key)")
        }
        try await f.session.kit.close(f.session.handle)
    }

    @Test func restrictedAppCannotReview() async throws {
        let f = try await makeFirstPartyReviewerFixture()
        let result = try await call(appLane(f, restricted: true), id: f.tunnelID, verdict: "accept")
        #expect(result.objectValue?["isError"] == .bool(true))
        #expect(result.objectValue?["structuredContent"]?.objectValue?["error"]?.objectValue?["code"] == .string("recall_policy_restricted"))
        #expect(result.objectValue?["structuredContent"]?.objectValue?["error"]?.objectValue?["message"] == .string("The active recall policy does not permit this operation."))
        #expect(try await f.session.kit.getTunnel(in: f.session.handle, id: f.tunnelID)?.lifecycle == .proposed)
    }
}
