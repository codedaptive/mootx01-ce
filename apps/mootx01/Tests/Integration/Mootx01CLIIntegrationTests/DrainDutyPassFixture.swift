// DrainDutyPassFixture.swift
//
// The shared setup of DrainDutyPassInstantTests: a real SQLite estate in the
// test's catalog scope, one captured source and RetryFactExtractor activated
// for it, and the process-environment span drain's settle runs in (also used by
// DrainWriteAheadLogIntegrationTests).

#if os(macOS)
import FactExtractionKit
import Foundation
import Testing
@_spi(Testing) import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitSQLite

struct DrainDutyPassFixture {
    let kit: GeniusLocusKit
    let handle: EstateHandle
    let storage: SQLiteStorage
    let record: EstateRecord
    let source: Drawer

    /// Provision an estate at `selector` (under the catalog scope's root), capture one
    /// source, permit fact extraction and activate RetryFactExtractor for that source.
    static func make(selector: String) async throws -> DrainDutyPassFixture {
        let root = try #require(CatalogScope.root)
        let record = try EstateCatalog.open(selecting: root.appendingPathComponent(selector).path).active
        try FileManager.default.createDirectory(at: record.directory, withIntermediateDirectories: true)
        let kit = GeniusLocusKit()
        let newDatabase = try #require(try EstateDatabaseClassifier.sqliteFile(at: record.databaseURL))
        let storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .sqlite(url: record.databaseURL)))
        let instant = Date()
        let handle = try await kit.provision(
            newDatabase: newDatabase, storage: storage,
            owner: OwnerCredentials(ownerIdentifier: "drain-duty-clock"),
            params: EstateProvisionParams(estateName: "drain-duty-clock", kind: .glk,
                zoomWindowLow: 1, zoomWindowHigh: 10, frameworkProfile: "KnowledgeWork",
                syncMode: .none, lifetime: .ephemeral),
            embeddingModels: [.deterministic], now: instant)
        let source = try await kit.capture(handle, CaptureFrame(
            content: "Jack's birthday is June 20th.", channel: .typed, room: "facts",
            latticeAnchor: .udc("000"), addedBy: "drain-duty-clock", embeddingModelID: "test-model-v1"),
            now: instant)
        try await kit.permitFactExtractionForTesting(for: handle, now: instant)
        _ = try await kit.activateFactExtractor(
            RetryFactExtractor(targetSourceID: source.id), recipeID: "drain-retry", for: handle)
        return DrainDutyPassFixture(kit: kit, handle: handle, storage: storage, record: record, source: source)
    }

    static func makeRootRebuildOwed(selector: String) async throws -> (record: EstateRecord, selector: String) {
        let root = try #require(CatalogScope.root)
        let path = root.appendingPathComponent(selector).path
        let record = try EstateCatalog.open(selecting: path).active
        try FileManager.default.createDirectory(at: record.directory, withIntermediateDirectories: true)
        let kit = GeniusLocusKit()
        let newDatabase = try #require(try EstateDatabaseClassifier.sqliteFile(at: record.databaseURL))
        let storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .sqlite(url: record.databaseURL)))
        let handle = try await kit.provision(
            newDatabase: newDatabase, storage: storage,
            owner: OwnerCredentials(ownerIdentifier: "drain-root-rebuild"),
            params: EstateProvisionParams(estateName: "drain-root-rebuild", kind: .glk,
                zoomWindowLow: 1, zoomWindowHigh: 10, frameworkProfile: "KnowledgeWork",
                syncMode: .none, lifetime: .ephemeral),
            embeddingModels: [.deterministic], now: Date())
        try await kit.setMeta(in: handle, key: "merkle_rollup_pending", value: "1")
        try await kit.close(handle)
        return (record, path)
    }

    /// Run `body` with `MOOTX01_SUBJECT_RIDER=0` in the process environment, where drain
    /// reads it, restoring the previous value on every path. The whole span holds the
    /// process environment exclusively (ProcessEnvironmentGate).
    static func withSubjectRiderOff<T>(_ body: () async throws -> T) async throws -> T {
        try await ProcessEnvironmentGate.exclusive {
            let key = "MOOTX01_SUBJECT_RIDER"
            let previous = ProcessInfo.processInfo.environment[key]
            setenv(key, "0", 1)
            defer {
                if let previous { setenv(key, previous, 1) } else { unsetenv(key) }
            }
            return try await body()
        }
    }
}
#endif
