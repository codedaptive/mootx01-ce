import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import ServingLib
import Testing
@testable import AriaMCP

/// A fresh storage did not classify as new, so there is no token to create its
/// estate's current layout with.
private struct NotANewEstateDatabase: Error {
    let state: EstateDatabaseState
}

// Pin fixture filing independently of wall-clock dispatch and trace reads.
private let fixtureCaptureInstant = Date(timeIntervalSince1970: 1_700_000_000)

/// Typed v2 similar recall: strict decode, one dispatcher round-trip on a
/// scratch in-memory estate with no registered corpus (the lane takes its empty
/// path and the envelope carries zero matches), and one on a provisioned estate
/// whose filed drawer comes back with its room name.
@Suite("ARIA v2 similar recall")
struct AriaV2SimilarRecallTests {
    @Test func requestRequiresQueryAndDefaultsLimit() throws {
        #expect(throws: JSONRPCError.self) {
            _ = try AriaV2SimilarRecallRequest(arguments: .object(["limit": .integer(5)]))
        }
        #expect(throws: JSONRPCError.self) {
            _ = try AriaV2SimilarRecallRequest(arguments: .object(["query": .string("x"), "limit": .integer(51)]))
        }
        let request = try AriaV2SimilarRecallRequest(arguments: .object(["query": .string("api timeout")]))
        #expect(request.query == "api timeout")
        #expect(request.limit == 10)
    }

    @Test func dispatcherRoundTripReturnsAResultEnvelope() async throws {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "similar-v2")
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: fixtureCaptureInstant)
        let handle = try await kit.open(storage: storage, owner: owner,
            identityKeyStore: InMemoryEstateIdentityKeyStore(), federate: true, now: fixtureCaptureInstant)
        let dispatcher = ToolDispatcher(kit: kit, handle: handle)
        let response = try await dispatcher.dispatch(name: "moot_recall_similar",
            arguments: .object(["query": .string("api timeout request gives up")]))
        let structured = response.objectValue?["structuredContent"]?.objectValue
        #expect(response.objectValue?["isError"] == .bool(false))
        #expect(structured?["tool"] == .string("moot_recall_similar"))
        #expect(structured?["data"]?.objectValue?["matches"]?.arrayValue != nil)
    }

    /// A drawer filed into wing "W", room "Kitchen" on an estate provisioned with
    /// the deterministic embedding model is among the float lane's hits for its own
    /// text, and its row carries the room display name "Kitchen".
    @Test func similarRecallRowCarriesTheFiledDrawersRoomName() async throws {
        let kit = GeniusLocusKit()
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let state = try await EstateDatabaseClassifier.classify(storage: storage)
        guard case .new(let newDatabase) = state else { throw NotANewEstateDatabase(state: state) }
        let handle = try await kit.provision(
            newDatabase: newDatabase,
            storage: storage,
            owner: OwnerCredentials(ownerIdentifier: "similar-v2-room"),
            params: EstateProvisionParams(
                estateName: "similar-v2-room", kind: .glk, zoomWindowLow: 1, zoomWindowHigh: 10,
                frameworkProfile: "KnowledgeWork", syncMode: .none, lifetime: .ephemeral),
            embeddingModels: [.deterministic], now: fixtureCaptureInstant)
        defer { Task { try? await kit.close(handle) } }
        let content = "the kettle was descaled on sunday"
        let frame = CaptureFrame(
            content: content, channel: .typed, room: "Kitchen",
            latticeAnchor: .udc("0"), addedBy: "similar-room-tests",
            embeddingModelID: "test-embed-v1", wing: "W")
        let drawer = try await kit.capture(handle, frame, mode: .impatient, now: fixtureCaptureInstant)
        let dispatcher = ToolDispatcher(kit: kit, handle: handle)

        let response = try await dispatcher.dispatch(name: "moot_recall_similar",
            arguments: .object(["query": .string(content)]))

        #expect(response.objectValue?["isError"] == .bool(false), "\(response)")
        let matches = response.objectValue?["structuredContent"]?.objectValue?["data"]?
            .objectValue?["matches"]?.arrayValue ?? []
        // Provisioning also files the charter drawers, which the float lane returns too.
        let row = try #require(
            matches.first { $0.objectValue?["memory_id"] == .string(drawer.id.lowercased()) }?.objectValue,
            "fixture: the float lane must return the filed drawer: \(response)")
        #expect(row["room"] == .string("Kitchen"), "the row must carry its drawer's room display name: \(response)")
    }
}
