// AriaV2FiledRowGuardTests.swift
//
// Guards filed memory visibility and readback through the selected-v2 dispatcher.
//
// Rust twins: rust/tests/aria_v2_filed_row_guard_tests.rs
// default_search_leaves_a_secret_filing_out_of_the_rows,
// impatient_filing_is_searchable_with_its_subject,
// public_filing_reads_back_public_active_and_trusted.

import AriaMCPTestSupport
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

@Suite("ARIA v2 filed row guards")
struct AriaV2FiledRowGuardTests {
    private func estate() async throws -> (GeniusLocusKit, EstateHandle, ToolDispatcher) {
        let kit = GeniusLocusKit()
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let state = try await EstateDatabaseClassifier.classify(storage: storage)
        guard case .new(let newDatabase) = state else { throw NotANewEstateDatabase(state: state) }
        let handle = try await kit.provision(
            newDatabase: newDatabase, storage: storage, owner: OwnerCredentials(ownerIdentifier: "filed-row-guards"),
            params: EstateProvisionParams(estateName: "Filed row guards", kind: .glk,
                zoomWindowLow: 1, zoomWindowHigh: 10, frameworkProfile: "KnowledgeWork",
                syncMode: .none, lifetime: .ephemeral),
            embeddingModels: [.deterministic], now: pinnedCaptureInstant)
        return (kit, handle, ToolDispatcher(kit: kit, handle: handle))
    }

    private func file(_ dispatcher: ToolDispatcher, arguments: [String: JSONValue]) async throws -> String {
        let reply = try await dispatcher.dispatch(name: "moot_file_memory", arguments: .object(arguments))
        #expect(reply.objectValue?["isError"] == .bool(false))
        return try #require(reply.objectValue?["structuredContent"]?.objectValue?["data"]?
            .objectValue?["memory_id"]?.stringValue)
    }

    // Guard, not fail-first: R-338 coverage removed from MootFoundationModelsKit.
    @Test func defaultSearchLeavesASecretFilingOutOfTheRows() async throws {
        let (kit, handle, dispatcher) = try await estate()
        defer { Task { try? await kit.close(handle) } }
        let secretSubject = "Private sentinel moonstone ledger"
        let normalID = try await file(dispatcher, arguments: [
            "content": .string("quartzfinch harbour normal sailing schedule"),
            "subject": .string("Normal sailing schedule"), "location": .string("notes"),
            "impatient": .bool(true),
        ])
        let secretID = try await file(dispatcher, arguments: [
            "content": .string("quartzfinch harbour confidential sailing schedule"),
            "subject": .string(secretSubject), "location": .string("notes"),
            "sensitivity": .string("secret"), "impatient": .bool(true),
        ])
        let reply = try await dispatcher.dispatch(name: "moot_memory_search", arguments: .object([
            "query": .string("quartzfinch harbour"), "answer": .string("never"),
        ]))
        #expect(reply.objectValue?["isError"] == .bool(false))
        let rows = try #require(reply.objectValue?["structuredContent"]?.objectValue?["data"]?
            .objectValue?["results"]?.arrayValue)
        #expect(rows.contains { $0.objectValue?["memory_id"] == .string(normalID) })
        #expect(!rows.contains { $0.objectValue?["memory_id"] == .string(secretID) })
        let wire = try #require(String(data: reply.encoded(), encoding: .utf8))
        #expect(!wire.contains(secretSubject))
    }

    // Guard, not fail-first: R-338 coverage removed from MootFoundationModelsKit.
    @Test func impatientFilingIsSearchableWithItsSubject() async throws {
        let (kit, handle, dispatcher) = try await estate()
        defer { Task { try? await kit.close(handle) } }
        let subject = "Distinctive chart title"
        let id = try await file(dispatcher, arguments: [
            "content": .string("kingfisher tidechart river passage navigation"),
            "subject": .string(subject), "location": .string("notes"), "impatient": .bool(true),
        ])
        let reply = try await dispatcher.dispatch(name: "moot_memory_search", arguments: .object([
            "query": .string("kingfisher tidechart"), "answer": .string("never"),
        ]))
        #expect(reply.objectValue?["isError"] == .bool(false))
        let rows = try #require(reply.objectValue?["structuredContent"]?.objectValue?["data"]?
            .objectValue?["results"]?.arrayValue)
        #expect(rows.contains { $0.objectValue?["memory_id"] == .string(id)
            && $0.objectValue?["subject"] == .string(subject) })
    }

    // Guard, not fail-first: R-338 coverage removed from MootFoundationModelsKit.
    // Rust renders exportability "public"; Swift renders "public_". The wire spelling fix
    // and INTERFACE bump are deferred under the coordinator's R-324 ruling.
    @Test func publicFilingReadsBackPublicActiveAndTrusted() async throws {
        let (kit, handle, dispatcher) = try await estate()
        defer { Task { try? await kit.close(handle) } }
        let id = try await file(dispatcher, arguments: [
            "content": .string("public harbour navigation bulletin"),
            "subject": .string("Harbour bulletin"), "location": .string("notes"),
            "exportability": .string("public"),
        ])
        let reply = try await dispatcher.dispatch(name: "moot_memory_get", arguments: .object([
            "memory_id": .string(id), "depth": .string("full"),
        ]))
        #expect(reply.objectValue?["isError"] == .bool(false))
        let rows = try #require(reply.objectValue?["structuredContent"]?.objectValue?["data"]?
            .objectValue?["memories"]?.arrayValue)
        let row = try #require(rows.first?.objectValue)
        #expect(row["exportability"] == .string("public_"))
        #expect(row["state"] == .string("active"))
        let trust = try #require(row["trust"]?.stringValue)
        #expect(["verbatim", "observed", "imported", "canonical"].contains(trust))
    }
}
