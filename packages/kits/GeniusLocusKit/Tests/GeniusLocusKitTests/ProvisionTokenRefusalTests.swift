// ProvisionTokenRefusalTests.swift
//
// `GeniusLocusKit.provision`'s step 0 against the new-database tokens it is
// given (S-523): a token minted for another database is refused, for the
// source and for a distinct backing store of any estate kind, and a distinct SQLite backing with
// no token is refused, since only `sqliteFile(at:)` can prove a SQLite
// database new. Each refusal is `underlyingEstateFailure` with the exact
// reason, and nothing is written to either storage. No real file is opened:
// the SQLite backing is `SQLiteConfiguredInMemoryStorage`.
//
// Rust twins (by name): a_fresh_sqlite_backing_without_a_token_is_refused,
// a_backing_token_for_another_database_is_refused,
// a_locus_only_backing_token_for_another_database_is_refused,
// a_token_minted_for_another_database_is_refused_by_provision.

import Foundation
import Testing
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import GeniusLocusKitTestSupport
@testable import GeniusLocusKit

@Suite("Provision refuses tokens that do not prove its databases new")
struct ProvisionTokenRefusalTests {
    private let owner = OwnerCredentials(ownerIdentifier: "provision-token-refusal")

    private var params: EstateProvisionParams {
        EstateProvisionParams(estateName: "Token refusal", kind: .glk, zoomWindowLow: 1, zoomWindowHigh: 10,
                              frameworkProfile: "KnowledgeWork", syncMode: .none, lifetime: .ephemeral)
    }

    private func inMemory() -> InMemoryStorage {
        InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
    }

    /// `body` is refused with `underlyingEstateFailure` whose reason is exactly
    /// `expected`, and `kit` admitted no estate.
    private func expectRefused(
        _ kit: GeniusLocusKit, exactly expected: String, _ body: () async throws -> EstateHandle
    ) async {
        do {
            let handle = try await body()
            Issue.record("expected the refusal \(expected), got \(handle)")
        } catch let GeniusLocusKitError.underlyingEstateFailure(reason) {
            #expect(reason == expected)
        } catch {
            Issue.record("expected underlyingEstateFailure, got \(error)")
        }
        #expect(await kit.handles.isEmpty, "no estate was admitted")
    }

    /// No PersistenceKit ledger: nothing was written to `storage`.
    private func expectUntouched(_ storage: any Storage, _ name: String) async throws {
        #expect(try await storage.schemaLedgerVersion(for: "GLKEstateFormat") == .absent,
                "nothing was written to the \(name)")
    }

    @Test("a fresh SQLite backing without a token is refused")
    func aFreshSqliteBackingWithoutATokenIsRefused() async throws {
        let kit = GeniusLocusKit()
        let source = inMemory()
        let sourceToken = try await newEstateDatabase(source)
        let backing = SQLiteConfiguredInMemoryStorage(
            url: FileManager.default.temporaryDirectory.appendingPathComponent("\(UUID().uuidString).sqlite3"))
        await expectRefused(kit, exactly: "backing database is neither new nor current: not an estate (tables but no PersistenceKit ledger)") {
            try await kit.provision(newDatabase: sourceToken, storage: source,
                                    corpusStorage: EstateBackingStorage(storage: backing, newDatabase: nil),
                                    owner: owner, params: params, embeddingModels: [.deterministic], now: fixedReferenceTime)
        }
        try await expectUntouched(source, "source")
        try await expectUntouched(backing, "backing")
    }

    @Test("a backing token minted for another database is refused")
    func aBackingTokenForAnotherDatabaseIsRefused() async throws {
        let kit = GeniusLocusKit()
        let source = inMemory()
        let sourceToken = try await newEstateDatabase(source)
        let backing = inMemory()
        let otherToken = try await newEstateDatabase(inMemory())
        await expectRefused(kit, exactly: "the backing new-database token was minted for another database") {
            try await kit.provision(newDatabase: sourceToken, storage: source,
                                    corpusStorage: EstateBackingStorage(storage: backing, newDatabase: otherToken),
                                    owner: owner, params: params, embeddingModels: [.deterministic], now: fixedReferenceTime)
        }
        try await expectUntouched(source, "source")
        try await expectUntouched(backing, "backing")
    }

    @Test("a LocusOnly estate's backing token minted for another database is refused")
    func aLocusOnlyBackingTokenForAnotherDatabaseIsRefused() async throws {
        let kit = GeniusLocusKit()
        let source = inMemory()
        let sourceToken = try await newEstateDatabase(source)
        let backing = inMemory()
        let otherToken = try await newEstateDatabase(inMemory())
        let locusOnly = EstateProvisionParams(
            estateName: "Token refusal", kind: .locusOnly, zoomWindowLow: 1, zoomWindowHigh: 10,
            frameworkProfile: "KnowledgeWork", syncMode: .none, lifetime: .ephemeral)
        await expectRefused(kit, exactly: "the backing new-database token was minted for another database") {
            try await kit.provision(newDatabase: sourceToken, storage: source,
                                    corpusStorage: EstateBackingStorage(storage: backing, newDatabase: otherToken),
                                    owner: owner, params: locusOnly, now: fixedReferenceTime)
        }
        try await expectUntouched(source, "source")
        try await expectUntouched(backing, "backing")
    }

    @Test("a source token minted for another database is refused")
    func aSourceTokenForAnotherDatabaseIsRefused() async throws {
        let kit = GeniusLocusKit()
        let source = inMemory()
        let otherToken = try await newEstateDatabase(inMemory())
        await expectRefused(kit, exactly: "the new-database token was minted for another database") {
            try await kit.provision(newDatabase: otherToken, storage: source,
                                    owner: owner, params: params, embeddingModels: [.deterministic], now: fixedReferenceTime)
        }
        try await expectUntouched(source, "source")
    }
}
