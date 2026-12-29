// AriaV2DataMobilityDirectTests+EstateBackedLowers.swift: JSON import and dataset filing and query against a real estate.

import AriaMCPWire
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import Testing
import VaultKit
import AriaMCPTestSupport
import ServingLib
@testable import AriaMCP

/// A fresh storage did not classify as new, so there is no token to create its
/// estate's current layout with.
private struct NotANewEstateDatabase: Error {
    let state: EstateDatabaseState
}

extension AriaV2DataMobilityDirectTests {
    @Test("JSON import projects real drawer identifiers as canonical lowercase UUIDs")
    func jsonImportCanonicalizesRealDrawerIDs() async throws {
        let kit = GeniusLocusKit()
        let storage = InMemoryStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .inMemory))
        let state = try await EstateDatabaseClassifier.classify(storage: storage)
        guard case .new(let newDatabase) = state else { throw NotANewEstateDatabase(state: state) }
        let handle = try await kit.provision(
            newDatabase: newDatabase,
            storage: storage,
            owner: OwnerCredentials(ownerIdentifier: "aria-v2-json-id-map"),
            params: EstateProvisionParams(
                estateName: "ARIA v2 JSON ID map",
                kind: .glk,
                zoomWindowLow: 1,
                zoomWindowHigh: 10,
                frameworkProfile: "KnowledgeWork",
                syncMode: .none, lifetime: .ephemeral),
            embeddingModels: [.deterministic], now: pinnedCaptureInstant)
        defer { Task { try? await kit.close(handle) } }

        let seed = scratchURL("aria-v2-json-id-map", "json")
        try Data("""
            {"format_version":1,"name":"canonical-id-map","records":[
              {"id":"source-record","content":"canonical id map sentinel","event_time":"2026-09-09T00:00:00Z","room":"tests/id-map","exportability":"public"}
            ]}
            """.utf8).write(to: seed)
        defer { try? FileManager.default.removeItem(at: seed) }

        let result = try await AriaV2DataMobility(
            authority: AriaV2GeniusLocusDataMobilityAuthority(
                kit: kit,
                handle: handle,
                selectedEstateID: handle.estateUUID,
                now: Date(timeIntervalSince1970: 1_788_912_000),
                serverIdentity: "test-server"))
            .execute(tool: "moot_json_import", arguments: .object(["path": .string(seed.path), "return_id_map": .bool(true)]))
        let map = try #require(result.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue?["id_map"]?.objectValue)
        let projected = try #require(map["source-record"]?.stringValue)
        let parsed = try #require(UUID(uuidString: projected))
        #expect(projected == parsed.uuidString.lowercased())
        #expect(map.count == 1)
        let persistedIDs = try await kit.allDrawers(in: handle).map(\.id)
        #expect(persistedIDs.contains { UUID(uuidString: $0) == parsed },
                "the returned canonical id_map UUID must identify a persisted drawer")
    }

    @Test("JSON import refusal then corrected retry writes only the corrected seed")
    func jsonImportFailureThenCorrectedRetryHasOneReceipt() async throws {
        let kit = GeniusLocusKit()
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let state = try await EstateDatabaseClassifier.classify(storage: storage)
        guard case .new(let newDatabase) = state else { throw NotANewEstateDatabase(state: state) }
        let handle = try await kit.provision(newDatabase: newDatabase, storage: storage, owner: OwnerCredentials(ownerIdentifier: "aria-v2-import-retry"), params: EstateProvisionParams(estateName: "retry", kind: .glk, zoomWindowLow: 1, zoomWindowHigh: 10, frameworkProfile: "KnowledgeWork", syncMode: .none, lifetime: .ephemeral), embeddingModels: [.deterministic], now: pinnedCaptureInstant)
        defer { Task { try? await kit.close(handle) } }
        let seed = scratchURL("aria-v2-import-retry", "json")
        defer { try? FileManager.default.removeItem(at: seed) }
        try Data("{not-json".utf8).write(to: seed)
        let mobility = AriaV2DataMobility(authority: AriaV2GeniusLocusDataMobilityAuthority(kit: kit, handle: handle, selectedEstateID: handle.estateUUID, now: Date(timeIntervalSince1970: 1_788_912_000), serverIdentity: "test-server"))
        let refused = try await mobility.execute(tool: "moot_json_import", arguments: .object(["path": .string(seed.path)]))
        #expect(refused.objectValue?["isError"] == .bool(true))
        try Data("{\"format_version\":1,\"name\":\"retry\",\"records\":[{\"id\":\"once\",\"content\":\"corrected retry\",\"event_time\":\"2026-09-09T00:00:00Z\",\"room\":\"handoff/room\",\"exportability\":\"public\"}]}".utf8).write(to: seed)
        let recovered = try await mobility.execute(tool: "moot_json_import", arguments: .object(["path": .string(seed.path)]))
        let data = try #require(recovered.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue)
        #expect(data["drawers_written"] == .integer(1))
        #expect(data["id_map"] == nil)
    }

    @Test("quiesced selected dataset filing refuses before a handle is captured")
    func quiescedSelectedDatasetFilingDoesNotCreateHandle() async throws {
        let (kit, handle, reopen) = try await makeMemoryTestEstate(
            ownerIdentifier: "aria-v2-quiesced-dataset-filing", now: pinnedCaptureInstant)

        let drawerIDsBefore = try await kit.allDrawers(in: handle).map(\.id)
        try await kit.quiesce(handle)
        #expect(await kit.mountState(for: handle) == .quiesced)
        let mobility = AriaV2DataMobility(authority: AriaV2GeniusLocusDataMobilityAuthority(
            kit: kit, handle: handle, selectedEstateID: handle.estateUUID,
            now: Date(timeIntervalSince1970: 1_788_912_000), serverIdentity: "test-server"))

        let result = try await mobility.execute(
            tool: "moot_file_dataset",
            arguments: .object([
                "name": .string("must-not-file"),
                "location": .string("tests/datasets"),
                "columns": .array([.object(["name": .string("label"), "type": .string("text")])]),
                "rows": .array([.object(["label": .string("blocked")])]),
            ]))
        #expect(result.objectValue?["isError"] == .bool(true),
                "quiesced dataset filing must be refused")
        let reopened = try await reopen()
        #expect(try await kit.allDrawers(in: reopened).map(\.id) == drawerIDsBefore,
                "a refused filing must not leave a dataset handle")
        try await kit.close(reopened)
    }

    @Test("coordinated typed filing drops the backend table after handle capture fails")
    func typedDatasetFilingRollsBackHandleCaptureFailure() async throws {
        let kit = GeniusLocusKit()
        let storage = InMemoryStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .inMemory))
        let owner = OwnerCredentials(ownerIdentifier: "aria-v2-dataset-handle-rollback")
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: pinnedCaptureInstant)
        let handle = try await kit.open(
            storage: storage, owner: owner, identityKeyStore: InMemoryEstateIdentityKeyStore(), now: pinnedCaptureInstant)
        defer { Task { try? await kit.close(handle) } }

        let datasetID = UUID()
        let store = try await kit.datasetStore(for: handle)
        await #expect(throws: DatasetFilingError.self) {
            _ = try await kit.fileDataset(handle, DatasetFilingFrame(
                datasetID: datasetID,
                schema: DatasetSchema(
                    columns: [ColumnDeclaration(name: "label", type: .text)],
                    primaryKeyColumn: nil),
                rows: [["label": .text("rollback")]],
                columns: [DatasetColumnSummary(name: "label", dataType: "TEXT")],
                sourceDescription: "selected v2 handle rollback",
                // The selected decoder rejects this public input before DDL;
                // use the typed frame to exercise its post-DDL capture rollback.
                room: "",
                addedBy: "aria-v2",
                udcCode: "000"), now: pinnedCaptureInstant)
        }
        await #expect(throws: StorageError.self) {
            _ = try await store.queryRows(
                id: datasetID, predicate: nil, orderBy: [], limit: nil, offset: nil, columns: nil)
        }
    }

    @Test("v2 dataset lower validates columns and comparison types against the handle")
    func datasetQueryUsesHandleSchemaBeforeStorage() async throws {
        let kit = GeniusLocusKit()
        let storage = InMemoryStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .inMemory))
        let state = try await EstateDatabaseClassifier.classify(storage: storage)
        guard case .new(let newDatabase) = state else { throw NotANewEstateDatabase(state: state) }
        let handle = try await kit.provision(
            newDatabase: newDatabase,
            storage: storage,
            owner: OwnerCredentials(ownerIdentifier: "aria-v2-dataset-schema"),
            params: EstateProvisionParams(
                estateName: "ARIA v2 dataset schema",
                kind: .glk,
                zoomWindowLow: 1,
                zoomWindowHigh: 10,
                frameworkProfile: "KnowledgeWork",
                syncMode: .none, lifetime: .ephemeral),
            embeddingModels: [.deterministic], now: pinnedCaptureInstant)
        defer { Task { try? await kit.close(handle) } }

        let filed = try await DatasetTools.directFileDataset(
            arguments: [
                "name": .string("typed-query"),
                "location": .string("tests/dataset"),
                "columns": .array([
                    .object(["name": .string("label"), "type": .string("text")]),
                    .object(["name": .string("score"), "type": .string("int")]),
                    .object(["name": .string("ratio"), "type": .string("float")]),
                    .object(["name": .string("enabled"), "type": .string("bool")]),
                ]),
                "rows": .array([
                    .object([
                        "label": .string("alpha"), "score": .integer(7),
                        "ratio": .double(1.5), "enabled": .bool(true),
                    ]),
                    .object([
                        "label": .string("beta"), "score": .integer(2),
                        "ratio": .double(3.5), "enabled": .bool(false),
                    ]),
                ]),
            ],
            kit: kit,
            handle: handle,
            now: Date(timeIntervalSince1970: 1_788_912_000))
        let datasetID = try #require(filed.objectValue?["dataset_id"]?.stringValue)

        let valid = try await DatasetTools.directDatasetQuery(
            arguments: [
                "id": .string(datasetID),
                "where": .object([
                    "and": .array([
                        .object(["col": .string("score"), "op": .string("gte"), "val": .integer(7)]),
                        .object(["col": .string("enabled"), "op": .string("eq"), "val": .bool(true)]),
                    ]),
                ]),
                "order_by": .array([.object(["col": .string("ratio"), "dir": .string("desc")])]),
                "columns": .array([.string("label"), .string("score")]),
            ],
            kit: kit,
            handle: handle)
        #expect(valid.objectValue?["rows_returned"] == .integer(1))
        #expect(valid.objectValue?["rows"]?.arrayValue?.first?.objectValue == [
            "label": .string("alpha"), "score": .integer(7),
        ])

        let invalidArguments: [[String: JSONValue]] = [
            ["where": .object(["col": .string("unknown"), "op": .string("neq"), "val": .integer(0)])],
            ["where": .object(["col": .string("enabled"), "op": .string("eq"), "val": .integer(1)])],
            ["where": .object(["col": .string("enabled"), "op": .string("lt"), "val": .bool(true)])],
            ["where": .object(["col": .string("score"), "op": .string("eq"), "val": .double(7.0)])],
            ["where": .object(["col": .string("ratio"), "op": .string("eq"), "val": .string("1.5")])],
            ["where": .object(["col": .string("label"), "op": .string("eq"), "val": .integer(7)])],
            ["order_by": .array([.object(["col": .string("unknown"), "dir": .string("asc")])])],
            ["order_by": .array([.object(["col": .string("score"), "dir": .string("ascending")])])],
            ["columns": .array([.string("")])],
            ["columns": .array([.string("unknown")])],
        ]
        for invalid in invalidArguments {
            var arguments = invalid
            arguments["id"] = .string(datasetID)
            do {
                _ = try await DatasetTools.directDatasetQuery(
                    arguments: arguments, kit: kit, handle: handle)
                Issue.record("Expected handle-schema validation to reject \(invalid)")
            } catch let error as JSONRPCError {
                #expect(error.code == JSONRPCErrorCode.invalidParams)
            }
        }
    }
}
