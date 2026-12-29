import Testing
import Foundation
import LocusKit
import GeniusLocusKit
import CorpusKit
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import QueueKit
@testable import VaultKit

/// VaultBridge import tests that drive a real GeniusLocusKit estate. The tests
/// here need a provisioned estate: GeniusLocusKit mounts a Corpus and its encode
/// queue, and the encode-stamp test opens an on-disk SQLite estate and reads its
/// `queue.sqlite`. The in-memory estate-import tests are in
/// VaultBridgeTests+EstateImport.swift. Integration by path (S-456). Filesystem
/// fixtures live in unique temporary directories that each test removes.
@Suite("VaultBridge import/export")
struct VaultBridgeTests {

    // MARK: - Encode-enqueue sweep after bulk vault import

    /// Open a PROVISIONED estate (with Corpus mounted) for encode-enqueue tests.
    ///
    /// `kit.provision()` wires the Corpus and dedicated encode queue so that
    /// `reindexMissing` can return > 0 after a bulk import. The
    /// `.deterministic` embedding model requires no model asset and is reproducible.
    private func openProvisionedEstate() async throws -> (GeniusLocusKit, EstateHandle) {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "vaultkit-encode-enqueue-tests")
        let config = EstateConfiguration(estateID: UUID(), backend: .inMemory)
        let storage = InMemoryStorage(configuration: config)
        let state = try await EstateDatabaseClassifier.classify(storage: storage)
        let token: NewEstateDatabase? = if case let .new(new) = state { new } else { nil }
        let newDatabase = try #require(token, "a fresh InMemory storage classifies as new, got \(state)")
        let params = EstateProvisionParams(
            estateName: "VaultKit Encode Enqueue Test Estate",
            kind: .glk,
            zoomWindowLow: 1,
            zoomWindowHigh: 10,
            frameworkProfile: "KnowledgeWork",
            syncMode: .none,
            lifetime: .ephemeral
        )
        let handle = try await kit.provision(newDatabase: newDatabase,
            storage: storage, owner: owner, params: params,
            embeddingModels: [.deterministic],
            now: Date(timeIntervalSince1970: 1_767_225_600)
        )
        return (kit, handle)
    }

    /// After a bulk vault import, `ImportReport.enqueuedForEncode` must be > 0.
    ///
    /// The bulk `captureBatch` path skips the per-item encode hook to keep the
    /// SQLite transaction bounded. A `reindexMissing` sweep after the batch write
    /// backfills the encode queue. This test verifies that at least one drawer is
    /// enqueued after a batch import into a provisioned estate (one that has a Corpus).
    @Test("bulk vault import enqueues imported drawers for semantic encoding")
    func bulkVaultImportEnqueuesDrawersForEncode() async throws {
        let (kit, handle) = try await openProvisionedEstate()
        let vaultURL = FileManager.default.temporaryDirectory
            .appendingPathComponent("vaultkit-bridge-\(UUID().uuidString)", isDirectory: true)
        defer { try? FileManager.default.removeItem(at: vaultURL) }

        // Write two notes into a temp vault; both will be captured via
        // captureBatch (count ≤ ImportPolicy.streamThreshold).
        let wing = "TestWing"
        let wingDir = vaultURL.appendingPathComponent(wing, isDirectory: true)
        try FileManager.default.createDirectory(at: wingDir, withIntermediateDirectories: true)
        try """
            ---
            wing: \(wing)
            room: RoomA
            ---
            Content of note A.
            """.write(to: wingDir.appendingPathComponent("RoomA.md"), atomically: true, encoding: .utf8)
        try """
            ---
            wing: \(wing)
            room: RoomB
            ---
            Content of note B.
            """.write(to: wingDir.appendingPathComponent("RoomB.md"), atomically: true, encoding: .utf8)

        let bridge = VaultBridge(kit: kit)
        let report = try await bridge.importVault(
            at: vaultURL, into: handle, now: Date(timeIntervalSince1970: 1_790_000_000))

        // At least the two imported drawers must have been enqueued for encode.
        // reindexMissing skips already-indexed drawers (idempotent) so the count
        // can equal the write count on a fresh estate.
        #expect(report.drawersWritten == 2,
                "both notes must be written: \(report)")
        #expect(report.enqueuedForEncode > 0,
                "bulk import must enqueue imported drawers for encoding; enqueuedForEncode=\(report.enqueuedForEncode)")
    }

    @Test("reconcile apply replies while a foreign lease holds the encode stream")
    func reconcileApplyRepliesWhileForeignLeaseHoldsEncodeStream() async throws {
        let dir = FileManager.default.temporaryDirectory
            .appendingPathComponent("vaultkit-reconcile-lease-\(UUID().uuidString)", isDirectory: true)
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: dir) }
        let lease = DrainLease(directory: dir, stream: "encode", instanceToken: "vaultkit-reconcile-observer")
        try #require(lease.tryAcquire(now: Date(timeIntervalSince1970: 4_102_444_800)))
        defer { lease.release() }

        let newDatabase = try #require(
            try EstateDatabaseClassifier.sqliteFile(at: dir.appendingPathComponent("estate.sqlite")))
        let configuration = EstateConfiguration(
            estateID: UUID(), backend: .sqlite(url: dir.appendingPathComponent("estate.sqlite")))
        let kit = GeniusLocusKit()
        let handle = try await kit.provision(newDatabase: newDatabase,
            storage: try SQLiteStorage(configuration: configuration),
            owner: OwnerCredentials(ownerIdentifier: "vaultkit-reconcile-lease-tests"),
            params: EstateProvisionParams(
                estateName: "VaultKit Reconcile Lease Estate", kind: .glk, zoomWindowLow: 1,
                zoomWindowHigh: 10, frameworkProfile: "KnowledgeWork", syncMode: .none,
                lifetime: .ephemeral),
            embeddingModels: [.deterministic], now: Date(timeIntervalSince1970: 1_767_225_600))

        let vault = dir.appendingPathComponent("vault", isDirectory: true)
        try FileManager.default.createDirectory(at: vault, withIntermediateDirectories: true)
        let paths: Set<String> = ["Alpha.md", "Beta.md", "Gamma.md"]
        for path in paths {
            try "---\nroom: research\n---\nContent for \(path).\n"
                .write(to: vault.appendingPathComponent(path), atomically: true, encoding: .utf8)
        }

        let (stream, continuation) = AsyncStream<Result<ImportReport?, any Error>>.makeStream()
        Task {
            do {
                let result = try await VaultBridge(kit: kit).importVaultReconciling(
                    at: vault, allPaths: paths, candidatePaths: [], into: handle,
                    now: Date(timeIntervalSince1970: 1_800_000_000), mode: .foreground)
                continuation.yield(.success(result.report))
            } catch {
                continuation.yield(.failure(error))
            }
        }
        let timeout = Task {
            do {
                try await Task.sleep(for: .seconds(10))
                continuation.yield(.success(nil))
            } catch {}
        }
        var iterator = stream.makeAsyncIterator()
        let result = try await iterator.next()?.get()
        timeout.cancel()
        continuation.finish()
        #expect(result != nil, "reconcile must reply without waiting for the encode lease")
        if let result {
            #expect(result.enqueuedForEncode == 3)
        }

        let queueStorage = try SQLiteStorage(
            configuration: try configuration.queueSibling(filename: "queue.sqlite"))
        try await PersistenceKitBackend.openSchema(on: queueStorage)
        let observer = QueueKit(backend: PersistenceKitBackend(storage: queueStorage))
        let jobs = try await observer.liveJobs(stream: StreamID(rawValue: "encode"))
        #expect(jobs.count == 3)
        let events = try await kit.auditEvents(handle, after: nil, limit: 10_000)
        #expect(events.filter { $0.verb == "reindexComplete" && $0.rowId == handle.estateUUID }.isEmpty)
        try await kit.close(handle)
    }

    // MARK: - Write instant on the encode queue

    /// A note import stamps the encode job it enqueues with the import's `now`
    /// (the write instant, epoch milliseconds in the job's HLC), read back from
    /// `queue.sqlite` beside a SQLite-backed estate with ephemeral lifetime.
    @Test("a note import stamps its encode job with the import instant")
    func importStampsEncodeJobWithImportInstant() async throws {
        let dir = FileManager.default.temporaryDirectory
            .appendingPathComponent("vaultkit-write-instant-\(UUID().uuidString)", isDirectory: true)
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: dir) }

        // A foreign lease on the encode stream, taken before the mount. Its
        // heartbeat is a fixed far-future instant, so the estate's own drain
        // worker claims nothing and the enqueued job stays on the queue.
        let lease = DrainLease(
            directory: dir, stream: "encode", instanceToken: "vaultkit-write-instant-observer")
        try #require(lease.tryAcquire(now: Date(timeIntervalSince1970: 4_102_444_800)))
        defer { lease.release() }

        let newDatabase = try #require(
            try EstateDatabaseClassifier.sqliteFile(at: dir.appendingPathComponent("estate.sqlite")),
            "estate.sqlite is absent in a fresh directory, so it is a new database")
        let configuration = EstateConfiguration(
            estateID: UUID(), backend: .sqlite(url: dir.appendingPathComponent("estate.sqlite")))
        let kit = GeniusLocusKit()
        let handle = try await kit.provision(newDatabase: newDatabase,
            storage: try SQLiteStorage(configuration: configuration),
            owner: OwnerCredentials(ownerIdentifier: "vaultkit-write-instant-tests"),
            params: EstateProvisionParams(
                estateName: "VaultKit Write Instant Estate", kind: .glk, zoomWindowLow: 1,
                zoomWindowHigh: 10, frameworkProfile: "KnowledgeWork", syncMode: .none,
                lifetime: .ephemeral),
            embeddingModels: [.deterministic], now: Date(timeIntervalSince1970: 1_767_225_600))

        let importInstant = Date(timeIntervalSince1970: 1_800_000_000)
        let note = NoteIR(
            stableSourceKey: "Inbox/Stamped",
            body: [Block(text: "A note imported under a held drain.")],
            frontmatter: [:])
        var tunnelSignatures: Set<[UInt8]> = []
        let outcome = try await DrawerMapping().importNote(
            note, kit: kit, handle: handle,
            existingLineageIDs: [], existingSensitivityByLineage: [:],
            tombstonedLineageIDs: [], existingContentByLineage: [:],
            existingTunnelSignatures: &tunnelSignatures, now: importInstant)
        guard case .written = outcome else {
            Issue.record("expected .written outcome, got \(outcome)")
            try await kit.close(handle)
            return
        }

        let queueStorage = try SQLiteStorage(
            configuration: try configuration.queueSibling(filename: "queue.sqlite"))
        try await PersistenceKitBackend.openSchema(on: queueStorage)
        let observer = QueueKit(backend: PersistenceKitBackend(storage: queueStorage))
        let jobs = try await observer.liveJobs(stream: StreamID(rawValue: "encode"))
        #expect(jobs.map { $0.submittedAt.physicalTime } == [1_800_000_000_000])
        try await kit.close(handle)
    }
}
