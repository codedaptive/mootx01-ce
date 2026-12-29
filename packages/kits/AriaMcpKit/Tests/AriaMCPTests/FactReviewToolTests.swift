// FactReviewToolTests.swift
//
// Contract 2.0.0 C17 through the full dispatch chain: fact rows carry
// `provisional`, `moot_fact_search` filters on it, and `moot_review_fact`
// accepts (clears it, audit verb `mutate`, reason `accepted`) or declines
// (retires through the retire path, reason `declined: <note>`) a provisional
// fact and refuses any other.

import Testing
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes
import AriaMCPTestSupport
import ServingLib
@testable import AriaMCP

private func data(_ result: JSONValue) -> [String: JSONValue]? {
    result.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue
}

/// A dispatcher over an in-memory estate holding one manual fact and two
/// provisional extracted facts.
private func seeded() async throws -> (ToolDispatcher, GeniusLocusKit, EstateHandle, manual: String, first: String, second: String) {
    let kit = GeniusLocusKit()
    let owner = OwnerCredentials(ownerIdentifier: "fact-review-tool-tests")
    let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
    _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: pinnedCaptureInstant)
    let handle = try await kit.open(
        storage: storage, owner: owner, identityKeyStore: InMemoryEstateIdentityKeyStore(), now: pinnedCaptureInstant)
    let now = Date(timeIntervalSince1970: 1_700_000_000)
    let provisional = KGFactExtractionMetadata(
        evidenceQuote: "", evidenceStart: -1, evidenceEnd: -1, evidenceStartUTF8Byte: -1, evidenceEndUTF8Byte: -1,
        sourceDigest: "", extractorProviderID: "test", extractorModelID: "tiny", extractorModelVersion: "1",
        extractionSchemaVersion: "1", searchProjection: "", searchProjectionVersion: "",
        operationalBitmap: KGFact.provisionalMask)
    let manual = try await kit.captureKGFact(handle, id: UUID().uuidString, subject: "Maya", predicate: "lives_in", object: "Oslo", now: now)
    let first = try await kit.captureKGFact(handle, id: UUID().uuidString, subject: "Maya", predicate: "age", object: "34",
                                            extraction: provisional, now: now)
    let second = try await kit.captureKGFact(handle, id: UUID().uuidString, subject: "Maya", predicate: "works_at", object: "Acme",
                                             extraction: provisional, now: now)
    let dispatcher = ToolDispatcher(kit: kit, handle: handle, serverIdentity: "aria-mcp-server")
    return (dispatcher, kit, handle, manual.id.lowercased(), first.id.lowercased(), second.id.lowercased())
}

private func search(_ dispatcher: ToolDispatcher, _ arguments: [String: JSONValue] = [:]) async throws -> [String: Bool] {
    let result = try await dispatcher.dispatch(name: "moot_fact_search", arguments: .object(arguments))
    let rows = data(result)?["facts"]?.arrayValue ?? []
    return Dictionary(uniqueKeysWithValues: rows.compactMap { row -> (String, Bool)? in
        guard let id = row.objectValue?["fact_id"]?.stringValue, case .bool(let provisional)? = row.objectValue?["provisional"] else { return nil }
        return (id, provisional)
    })
}

@Suite("moot_review_fact and the provisional fact row")
struct FactReviewToolTests {
    @Test("every fact row carries provisional, and the filter selects provisional or accepted facts")
    func searchShowsAndFiltersProvisional() async throws {
        let (dispatcher, _, _, manual, first, second) = try await seeded()
        #expect(try await search(dispatcher) == [manual: false, first: true, second: true])
        #expect(try await search(dispatcher, ["filter": .string("provisional")]) == [first: true, second: true])
        #expect(try await search(dispatcher, ["filter": .string("accepted")]) == [manual: false])
        await #expect(throws: JSONRPCError.self) {
            _ = try await dispatcher.dispatch(name: "moot_fact_search", arguments: .object(["filter": .string("userConfirmed")]))
        }
    }

    @Test("accept clears provisional and records the accept; decline retires with the note")
    func acceptAndDecline() async throws {
        let (dispatcher, kit, handle, manual, first, second) = try await seeded()
        let accepted = try await dispatcher.dispatch(name: "moot_review_fact",
            arguments: .object(["fact_id": .string(first), "decision": .string("accept")]))
        #expect(data(accepted)?.isEmpty == true)
        #expect(accepted.objectValue?["content"]?.arrayValue?.first?.objectValue?["text"] == .string("Accepted fact."))
        let acceptEvent = try #require(try await kit.auditTrail(in: handle, rowID: first).last)
        #expect(acceptEvent.verb == "mutate" && acceptEvent.reason == "accepted" && acceptEvent.actor == "aria-mcp-server")

        let declined = try await dispatcher.dispatch(name: "moot_review_fact",
            arguments: .object(["fact_id": .string(second), "decision": .string("decline"), "note": .string("wrong employer")]))
        #expect(data(declined)?.isEmpty == true)
        #expect(declined.objectValue?["content"]?.arrayValue?.first?.objectValue?["text"] == .string("Declined and retired fact."))
        let declineEvent = try #require(try await kit.auditTrail(in: handle, rowID: second).last)
        #expect(declineEvent.verb == "retract" && declineEvent.reason == "declined: wrong employer")
        #expect(try await search(dispatcher) == [manual: false, first: false])
    }

    @Test("a fact that is not provisional, an unknown fact and a bad decision are refused")
    func refusals() async throws {
        let (dispatcher, _, _, manual, _, _) = try await seeded()
        func refusalCode(_ arguments: [String: JSONValue]) async throws -> String? {
            // A malformed call may be refused by the decoder before dispatch; it is then an invalid argument.
            do {
                let result = try await dispatcher.dispatch(name: "moot_review_fact", arguments: .object(arguments))
                return result.objectValue?["structuredContent"]?.objectValue?["error"]?.objectValue?["code"]?.stringValue
            } catch let error as JSONRPCError where error.code == JSONRPCErrorCode.invalidParams {
                return "invalid_argument"
            }
        }
        for decision in ["accept", "decline"] {
            #expect(try await refusalCode(["fact_id": .string(manual), "decision": .string(decision)]) == "fact_not_provisional")
        }
        #expect(try await refusalCode(["fact_id": .string(UUID().uuidString.lowercased()), "decision": .string("accept")]) == "invalid_argument")
        #expect(try await refusalCode(["fact_id": .string(manual), "decision": .string("reject")]) == "invalid_argument")
        #expect(try await search(dispatcher)[manual] == false)
    }
}
