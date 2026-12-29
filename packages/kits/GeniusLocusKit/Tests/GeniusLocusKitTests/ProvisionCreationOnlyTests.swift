// ProvisionCreationOnlyTests.swift
//
// Provisioning is creation only (S-234 R-3, S-195, S-213). Entry point:
// `GeniusLocusKit.provision(newDatabase:storage:corpusStorage:owner:params:now:)`,
// which takes the classifier's token for its source, and for a new distinct
// backing store, and checks them before `Estate.create`. SQLite tokens are
// read from the path before the storage is built; InMemory tokens from the
// storage before any store opens on it.
//
// - G5: a source that already holds the PersistenceKit ledger and no stamp is
//   never minted a token, so it cannot reach provision as new. A distinct
//   backing store in that state, passed without a token, is refused before
//   any write: no stamp, the manifest unchanged, no GLK schema opened, no
//   handle in the registry.
// - G5 (S-234 R-3): re-provisioning a storage that already holds an estate, with
//   the token its first provision took, is refused before any write
//   (manifest and stamp unchanged).
// - A token minted for another database is refused before any write.
// - G6: a new source, and a new distinct backing, are stamped current.
// Every gate runs on InMemory and on SQLite.
//
// The Rust twin is rust/tests/provision_creation_only_tests.rs.

import Foundation
import Testing
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import GeniusLocusKitTestSupport
@testable import GeniusLocusKit

@Suite("Provision is creation only (R-3)", .scratchDirectory)
struct ProvisionCreationOnlyTests {
    private let owner = OwnerCredentials(ownerIdentifier: "provision-creation-only")

    private func storage() -> InMemoryStorage {
        InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
    }

    private var params: EstateProvisionParams {
        EstateProvisionParams(estateName: "Creation only", kind: .glk, zoomWindowLow: 1, zoomWindowHigh: 10,
                              frameworkProfile: "KnowledgeWork", syncMode: .none, lifetime: .ephemeral)
    }

    /// Every manifest row, for a before/after comparison: a refusal before any
    /// write leaves them exactly as they were.
    private func manifestRows(_ storage: any Storage) async throws -> [[String: TypedValue]] {
        try await storage.rowStore.query(table: "manifest", where: nil, orderBy: [], limit: nil, offset: nil)
            .map(\.values)
    }

    /// The GLK schemas provision opens on a new store that are registered on
    /// `storage`: empty means provision opened none.
    private func glkLayoutRegistered(_ storage: any Storage) async throws -> [String] {
        var registered: [String] = []
        for kitID in [PreferredWorkerStore.schemaDeclaration.kitID, DerivationStore.schemaDeclaration.kitID,
                      EstatePreferenceTable.schemaDeclaration.kitID,
                      GeniusLocusKitSchema.estateSchemaDeclaration.kitID] {
            if try await storage.currentSchemaVersion(for: kitID) > 0 { registered.append(kitID) }
        }
        return registered
    }

    private func sqliteURL() -> URL {
        TestScratch.directory.appendingPathComponent("provision-creation-\(UUID().uuidString).sqlite3")
    }

    private func sqliteStorage(at url: URL) throws -> SQLiteStorage {
        try SQLiteStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .sqlite(url: url, busyTimeout: 5.0)))
    }

    private func stamp(of storage: any Storage) async throws -> EstateFormatVersion? {
        try await EstateFormatStore(storage: storage).readIfPresent()
    }

    /// The call is refused with `underlyingEstateFailure` naming `needle`.
    private func expectRefused(naming needle: String, _ body: () async throws -> EstateHandle) async {
        do {
            let handle = try await body()
            Issue.record("expected a refusal naming \(needle), got \(handle)")
        } catch let GeniusLocusKitError.underlyingEstateFailure(reason) {
            #expect(reason.contains(needle), "the refusal names the cause (\(needle)), got \(reason)")
        } catch {
            Issue.record("expected underlyingEstateFailure, got \(error)")
        }
    }

    /// The call is refused with `underlyingEstateFailure` whose reason is
    /// exactly `expected`.
    private func expectRefused(exactly expected: String, _ body: () async throws -> EstateHandle) async {
        do {
            let handle = try await body()
            Issue.record("expected the refusal \(expected), got \(handle)")
        } catch let GeniusLocusKitError.underlyingEstateFailure(reason) {
            #expect(reason == expected)
        } catch {
            Issue.record("expected underlyingEstateFailure, got \(error)")
        }
    }

    /// A new database of the backend under test, with its token: InMemory,
    /// minted on the storage before any store opens on it, or SQLite on a new
    /// file, minted from the path before the storage is built.
    private func newDatabase(sqlite: Bool) async throws -> (storage: any Storage, token: NewEstateDatabase) {
        guard sqlite else {
            let storage = storage()
            return (storage, try await newEstateDatabase(storage))
        }
        let url = sqliteURL()
        let token = try newEstateDatabase(at: url)
        return (try sqliteStorage(at: url), token)
    }

    // Duration: a successful provision wires a GLK estate (Corpus, vector
    // store, default-wing seeding with inline encode), which takes several
    // seconds; this gate needs one full provision to prove the stamps.
    @Test("G6: a new source and a new distinct backing are stamped current", arguments: [false, true])
    func newSourceAndBackingAreStampedCurrent(sqlite: Bool) async throws {
        let kit = GeniusLocusKit()
        let (source, sourceToken) = try await newDatabase(sqlite: sqlite)
        let (backing, backingToken) = try await newDatabase(sqlite: sqlite)
        _ = try await kit.provision(newDatabase: sourceToken, storage: source,
                                    corpusStorage: EstateBackingStorage(storage: backing, newDatabase: backingToken),
                                    owner: owner, params: params, embeddingModels: [.deterministic], now: fixedReferenceTime)
        #expect(try await stamp(of: source) == .current, "source stamp")
        #expect(try await stamp(of: backing) == .current, "backing stamp")
    }

    @Test("G5: a source with a ledger and no stamp is refused a new-database token", arguments: [false, true])
    func initializedUnstampedSourceIsRefused(sqlite: Bool) async throws {
        let url = sqliteURL()
        let source: any Storage = sqlite ? try sqliteStorage(at: url) : storage()
        _ = try await LocusKit.Estate.create(storage: source, owner: owner, now: fixedReferenceTime)
        if sqlite {
            #expect(try EstateDatabaseClassifier.sqliteFile(at: url) == nil, "an initialized file is not new")
            #expect(try await EstateDatabaseClassifier.classifyExistingSQLite(storage: source) == .migrationRequired)
        } else {
            #expect(try await EstateDatabaseClassifier.classify(storage: source) == .migrationRequired)
        }
    }

    @Test("a token minted for another database is refused before any write", arguments: [false, true])
    func tokenForAnotherDatabaseIsRefused(sqlite: Bool) async throws {
        let kit = GeniusLocusKit()
        let (source, _) = try await newDatabase(sqlite: sqlite)
        let (_, otherToken) = try await newDatabase(sqlite: sqlite)
        await expectRefused(exactly: "the new-database token was minted for another database") {
            try await kit.provision(newDatabase: otherToken, storage: source, owner: owner, params: params,
                                    embeddingModels: [.deterministic], now: fixedReferenceTime)
        }
        #expect(try await stamp(of: source) == nil, "no stamp was written")
        #expect(try await source.schemaLedgerVersion(for: "GLKEstateFormat") == .absent, "nothing was written to the source")
        #expect(await kit.handles.isEmpty, "no estate was admitted")
    }

    @Test("G5: a distinct backing with a ledger and no stamp is refused before any write", arguments: [false, true])
    func initializedUnstampedBackingIsRefused(sqlite: Bool) async throws {
        let kit = GeniusLocusKit()
        let (source, sourceToken) = try await newDatabase(sqlite: sqlite)
        let backing: any Storage = sqlite ? try sqliteStorage(at: sqliteURL()) : storage()
        _ = try await LocusKit.Estate.create(storage: backing, owner: owner, now: fixedReferenceTime)
        let backingManifest = try await manifestRows(backing)
        await expectRefused(exactly: "backing database is neither new nor current: estate format stamp missing; run mootx01 upgrade") {
            try await kit.provision(newDatabase: sourceToken, storage: source,
                                    corpusStorage: EstateBackingStorage(storage: backing, newDatabase: nil),
                                    owner: owner, params: params, embeddingModels: [.deterministic], now: fixedReferenceTime)
        }
        #expect(try await stamp(of: source) == nil, "no source stamp was written")
        #expect(try await stamp(of: backing) == nil, "no backing stamp was written")
        #expect(try await source.schemaLedgerVersion(for: "GLKEstateFormat") == .absent, "nothing was written to the source")
        #expect(try await manifestRows(backing) == backingManifest, "the backing manifest is unchanged")
        #expect(try await glkLayoutRegistered(backing).isEmpty, "no GLK schema was opened on the backing")
        #expect(await kit.handles.isEmpty, "no estate was admitted")
    }

    // Duration: the first provision wires a full GLK estate (several seconds,
    // as G6); the refusal under test needs an estate that exists.
    @Test("G5 (R-3): re-provisioning a storage that holds an estate is refused before any write", arguments: [false, true])
    func reprovisioningIsRefused(sqlite: Bool) async throws {
        let (source, token) = try await newDatabase(sqlite: sqlite)
        let first = GeniusLocusKit()
        _ = try await first.provision(newDatabase: token, storage: source, owner: owner, params: params,
                                      embeddingModels: [.deterministic], now: fixedReferenceTime)
        let manifest = try await manifestRows(source)
        let second = GeniusLocusKit()
        await expectRefused(naming: "source database is not new: stamped") {
            try await second.provision(newDatabase: token, storage: source, owner: owner, params: params,
                                       embeddingModels: [.deterministic], now: fixedReferenceTime)
        }
        #expect(await second.handles.isEmpty, "no estate was admitted")
        #expect(try await manifestRows(source) == manifest, "the manifest is unchanged")
        #expect(try await stamp(of: source) == .current, "the estate is unchanged")
    }
}
