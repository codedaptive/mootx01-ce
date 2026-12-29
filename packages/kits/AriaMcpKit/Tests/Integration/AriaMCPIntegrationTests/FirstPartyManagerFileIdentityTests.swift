import Foundation
import Testing
import GeniusLocusKit
import LocusKit
import ServingLib
@testable import AriaMCP

@Suite("First-party manager file identity")
struct FirstPartyManagerFileIdentityTests {
    @Test(arguments: [
        FirstPartyRecallPolicy.noGrant,
        FirstPartyRecallPolicy(maximumSensitivity: .normal, exportability: .any),
    ])
    func managerFilesWithFirstPartyIdentity(policy: FirstPartyRecallPolicy) async throws {
        let f = try await makeFirstPartyReviewerFixture(policy: policy)
        let lane = try await firstPartyManagerLane(f)
        let response = try #require(await lane.handle(
            JSONRPCRequest(id: .integer(1), method: "tools/call", params: .object([
                "name": .string("moot_file_memory"),
                "arguments": .object([
                    "content": .string("A first-party memory"), "subject": .string("First-party identity"),
                    "location": .string("review"),
                ]),
                "first_party_provider": firstPartyCompatibility,
            ]))))
        guard case .result(let result) = response.payload else {
            throw JSONRPCError(code: JSONRPCErrorCode.internalError, message: "expected tool result")
        }
        #expect(result.objectValue?["isError"] == .bool(false))
        let id = try #require(result.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue?["memory_id"]?.stringValue)
        let storedID = try #require(UUID(uuidString: id)).uuidString
        let drawer = try #require(try await f.session.kit.drawerById(in: f.session.handle, rowID: storedID))
        #expect(drawer.addedBy == "FirstPartyProvider")
    }

    @Test(arguments: ["retire", "accept", "decline"])
    func managerSettlesFactWithFirstPartyIdentity(operation: String) async throws {
        let f = try await makeFirstPartyReviewerFixture(policy: .noGrant)
        let metadata = KGFactExtractionMetadata(
            evidenceQuote: "", evidenceStart: -1, evidenceEnd: -1, evidenceStartUTF8Byte: -1, evidenceEndUTF8Byte: -1,
            sourceDigest: "", extractorProviderID: "test", extractorModelID: "tiny", extractorModelVersion: "1",
            extractionSchemaVersion: "1", searchProjection: "", searchProjectionVersion: "",
            operationalBitmap: operation == "retire" ? 0 : KGFact.provisionalMask)
        let fact = try await f.session.kit.captureKGFact(f.session.handle, id: UUID().uuidString,
            subject: "First-party identity", predicate: "settles", object: operation, extraction: metadata, now: Date())
        let lane = try await firstPartyManagerLane(f)
        var arguments: [String: JSONValue] = ["fact_id": .string(fact.id.lowercased())]
        if operation != "retire" { arguments["decision"] = .string(operation) }
        let response = try #require(await lane.handle(
            JSONRPCRequest(id: .integer(1), method: "tools/call", params: .object([
                "name": .string(operation == "retire" ? "moot_retire_fact" : "moot_review_fact"),
                "arguments": .object(arguments), "first_party_provider": firstPartyCompatibility,
            ]))))
        guard case .result(let result) = response.payload else {
            throw JSONRPCError(code: JSONRPCErrorCode.internalError, message: "expected tool result")
        }
        #expect(result.objectValue?["isError"] == .bool(false))
        let events = try await f.session.kit.auditTrail(in: f.session.handle, rowID: fact.id)
        #expect(events.count == 1)
        let event = try #require(events.first)
        #expect(event.actor == "FirstPartyProvider")
    }

    @Test func managerFilesFactWithFirstPartyIdentity() async throws {
        let f = try await makeFirstPartyReviewerFixture(policy: .noGrant)
        let lane = try await firstPartyManagerLane(f)
        let response = try #require(await lane.handle(
            JSONRPCRequest(id: .integer(1), method: "tools/call", params: .object([
                "name": .string("moot_file_fact"),
                "arguments": .object([
                    "subject": .string("First-party identity"),
                    "predicate": .string("files"),
                    "object": .string("a fact"),
                ]),
                "first_party_provider": firstPartyCompatibility,
            ]))))
        guard case .result(let result) = response.payload else {
            throw JSONRPCError(code: JSONRPCErrorCode.internalError, message: "expected tool result")
        }
        #expect(result.objectValue?["isError"] == .bool(false))
        let fact = try #require(try await f.session.kit.recallKGFacts(f.session.handle).first {
            $0.subject == "First-party identity" && $0.predicate == "files" && $0.object == "a fact"
        })
        #expect(fact.addedBy == "FirstPartyProvider")
    }
}
