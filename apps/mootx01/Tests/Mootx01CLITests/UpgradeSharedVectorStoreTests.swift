// UpgradeSharedVectorStoreTests.swift
//
// `mootx01 upgrade` reaches an estate's vector rows through two steps: the
// span-encode backfill and the vector reclaim. Both must take their
// VectorStore from `VectorStore.shared(for:sidecarURL:)`, so that a caller
// already holding the store of a storage gets that same store back from the
// step, and a store opened with a different sidecar makes the step throw
// `SynapseKitError.storeConfigurationMismatch` instead of a second store being
// built over the same storage.
//
// Every test holds its store on the same storage object it hands to the step,
// because the registry is keyed on storage identity. The held store is kept
// alive with `withExtendedLifetime` to the end of the test: the registry holds
// stores weakly, so a store released early would drop out of the lookup and
// the test would prove nothing.
//
// SwiftPM gives this test target `mootx01` as its only direct dependency. The
// SynapseKit, PersistenceKit and LocusKit symbols are reached transitively.

import Foundation
import Testing
import LocusKit
import PersistenceKit
import PersistenceKitSQLite
import SynapseKit
@testable import mootx01

@Suite("Upgrade steps resolve the one shared VectorStore per storage")
struct UpgradeSharedVectorStoreTests {

    private static let filedAt = Date(timeIntervalSince1970: 1_700_000_000)

    /// One temporary directory per test, holding the estate file, an empty
    /// data directory for the backfill's model resolver, and the path of the
    /// sidecar the held store is opened with. The caller removes `root`.
    private struct Fixture {
        let root: URL
        let configuration: EstateConfiguration

        /// A sidecar path that differs from the one the lookup in each test
        /// asks for (none), so a held store opened with it must be refused.
        var sidecarURL: URL { root.appendingPathComponent("other.vec") }

        /// The directory the backfill searches first for its model
        /// (`<dataDirectory>/models/<id>`). It is empty, so no model is
        /// installed and a backfill that gets past the lookup can only return
        /// a model-unavailable report, never an encoded result.
        var dataDirectory: URL { root.appendingPathComponent("data", isDirectory: true) }

        init() throws {
            let root = FileManager.default.temporaryDirectory
                .appendingPathComponent("mootx01-shared-vector-store-\(UUID().uuidString)",
                                        isDirectory: true)
            // Creating `data` creates `root` with it.
            try FileManager.default.createDirectory(
                at: root.appendingPathComponent("data", isDirectory: true),
                withIntermediateDirectories: true)
            self.root = root
            self.configuration = EstateConfiguration(
                estateID: UUID(),
                backend: .sqlite(url: root.appendingPathComponent("estate.sqlite"), busyTimeout: 5.0))
        }

        /// Creates the LocusKit tables on the estate file over a throwaway
        /// connection, the way the upgrade's migration catalog has already
        /// done before the backfill opens its own connection. The backfill
        /// reads `encoder_models` before its DrawerStore declares any schema,
        /// so the table has to exist on disk for the read to succeed.
        func migrateLocusKitTables() async throws {
            let migrator = try SQLiteStorage(configuration: configuration)
            try await LocusKitSchema.openCurrent(migrator)
            await migrator.close()
        }

        /// A fresh connection over the estate file with the vector schema
        /// declared, the way the backfill and the reclaim open their storage.
        /// The schema is needed because the reclaim deletes by the declared
        /// primary key of `vectors`.
        func openVectorStorage() async throws -> SQLiteStorage {
            let storage = try SQLiteStorage(configuration: configuration)
            try await storage.open(schema: VectorStore.schemaDeclaration)
            return storage
        }
    }

    /// A float32 payload in the little-endian byte layout the float lane writes.
    private static func floatPayload(_ values: [Float]) -> VectorPayload {
        var bytes: [UInt8] = []
        for value in values {
            withUnsafeBytes(of: value.bitPattern.littleEndian) { bytes.append(contentsOf: $0) }
        }
        return VectorPayload(kind: .float32, dim: UInt32(values.count), bytes: bytes)
    }

    /// Every `model_id` left in the `vectors` table, one entry per row.
    private static func modelIDs(in storage: SQLiteStorage) async throws -> [String] {
        try await storage.rowStore.query(
            table: "vectors", where: .isTrue, orderBy: [], limit: nil, offset: nil)
            .compactMap { row -> String? in
                if case let .text(id) = row["model_id"] ?? .null { return id }
                return nil
            }
    }

    /// The span-encode backfill must take its store through the shared lookup
    /// as its first action. A storage whose live store was opened with another
    /// sidecar must make `run` throw `storeConfigurationMismatch`. If the
    /// backfill builds its own store instead, `run` returns a report without
    /// throwing, and this test fails on that report.
    @Test("the span backfill throws storeConfigurationMismatch when the storage's live store has another sidecar")
    func backfillRefusesMismatchedHeldStore() async throws {
        let fixture = try Fixture()
        defer { try? FileManager.default.removeItem(at: fixture.root) }
        try await fixture.migrateLocusKitTables()
        let storage = try await fixture.openVectorStorage()
        let held = try VectorStore.shared(for: storage, sidecarURL: fixture.sidecarURL)

        do {
            let report = try await SpanEncodeBackfill.run(
                storage: storage, dataDirectory: fixture.dataDirectory,
                now: Self.filedAt, computeUnit: .cpu)
            Issue.record("the backfill must refuse the storage whose store has another sidecar; it returned \(report)")
        } catch SynapseKitError.storeConfigurationMismatch(_) {
            // The shared lookup refused the second opener, as required.
        } catch {
            Issue.record("expected SynapseKitError.storeConfigurationMismatch; got \(error)")
        }
        // The refused lookup returns before the encoder registry is seeded, so the
        // registry holds no active row after the step.
        let active = try await EncoderModelStore(storage: storage).active()
        #expect(active == nil,
                "the refused lookup must fail before the encoder registry is seeded; active row: \(String(describing: active))")
        await storage.close()
        withExtendedLifetime(held) {}
    }

    /// The vector reclaim must take its store through the shared lookup as its
    /// first action. The same held store, opened with another sidecar, must
    /// make `reclaimVectorRows` throw `storeConfigurationMismatch` rather than
    /// reclaim through a second store over the same storage.
    @Test("the vector reclaim throws storeConfigurationMismatch when the storage's live store has another sidecar")
    func reclaimRefusesMismatchedHeldStore() async throws {
        let fixture = try Fixture()
        defer { try? FileManager.default.removeItem(at: fixture.root) }
        try await fixture.migrateLocusKitTables()
        let storage = try await fixture.openVectorStorage()
        let held = try VectorStore.shared(for: storage, sidecarURL: fixture.sidecarURL)

        do {
            let counts = try await UpgradeCommand.reclaimVectorRows(
                storage: storage, retiredModelIDs: ["ppmi-v1"])
            Issue.record("the reclaim must refuse the storage whose store has another sidecar; it returned \(counts)")
        } catch SynapseKitError.storeConfigurationMismatch(_) {
            // The shared lookup refused the second opener, as required.
        } catch {
            Issue.record("expected SynapseKitError.storeConfigurationMismatch; got \(error)")
        }
        await storage.close()
        withExtendedLifetime(held) {}
    }

    /// The positive case: with the storage's store held without a sidecar, the
    /// reclaim must run on that same store. The held store serves the seeded
    /// `ppmi-v1` row from its in-memory float index before the reclaim. The
    /// reclaim then retires that row and keeps the live `lsa-v1` row.
    ///
    /// Asserts: the reclaim succeeds over the held store (no mismatch, since
    /// neither side names a sidecar), retires exactly the ppmi-v1 row, and leaves
    /// the live lsa-v1 row in place. After the reclaim, the same `ppmi-v1` probe
    /// through the held store returns no `ppmi-v1` hit. The held store drops a
    /// retired model's float index when the reclaim runs on it, so that last
    /// assertion holds only when the reclaim ran on the held store and not on a
    /// second store built over the same storage.
    @Test("the vector reclaim reuses the storage's held store, reclaims the retired ppmi-v1 row and keeps the live lsa-v1 row")
    func reclaimReusesHeldStore() async throws {
        let fixture = try Fixture()
        defer { try? FileManager.default.removeItem(at: fixture.root) }
        try await fixture.migrateLocusKitTables()
        let storage = try await fixture.openVectorStorage()
        let held = try VectorStore.shared(for: storage)

        try await held.addPayload(
            itemID: "drawer-a", vectorIndex: 1, payload: Self.floatPayload([1, 0, 0, 0]),
            modelID: "ppmi-v1", modelVersion: "1.1.0", filedAt: Self.filedAt)
        try await held.addPayload(
            itemID: "drawer-b", vectorIndex: 1, payload: Self.floatPayload([0, 1, 0, 0]),
            modelID: "lsa-v1", modelVersion: "1.1.0", filedAt: Self.filedAt)
        try await held.flush()

        // Precondition: the held store serves the seeded ppmi-v1 row from memory.
        // `#require` stops the test here, so a missing row cannot make the
        // post-reclaim assertion pass for the wrong reason.
        let ppmiProbe: [Float] = [1, 0, 0, 0]
        let before = try await held.findNearestFloat(probe: ppmiProbe, modelID: "ppmi-v1", limit: 5)
        try #require(before.contains { $0.itemID == "drawer-a" && $0.modelID == "ppmi-v1" },
                     "the held store must serve the seeded ppmi-v1 row from memory before the reclaim; hits: \(before)")

        let counts = try await UpgradeCommand.reclaimVectorRows(
            storage: storage, retiredModelIDs: ["ppmi-v1"])
        let survivors = try await Self.modelIDs(in: storage)

        #expect(counts.retiredModelRows == 1,
                "only the ppmi-v1 row is retired; got \(counts)")
        #expect(survivors.filter { $0 == "lsa-v1" }.count == 1,
                "the live lsa-v1 row survives the reclaim; rows left: \(survivors)")
        #expect(!survivors.contains("ppmi-v1"),
                "the ppmi-v1 row is gone; rows left: \(survivors)")

        let after = try await held.findNearestFloat(probe: ppmiProbe, modelID: "ppmi-v1", limit: 5)
        #expect(after.allSatisfy { $0.modelID != "ppmi-v1" },
                "the held store still serves ppmi-v1 from memory after the reclaim; the reclaim did not run on the held store; hits: \(after)")
        await storage.close()
        withExtendedLifetime(held) {}
    }
}
