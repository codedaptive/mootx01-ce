// WriteInstantTests.swift
// WriteInstantTests: encode jobs carry the write instant, not the filed date.

import Testing
import Foundation
import LocusKit
import CorpusKit
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import SynapseKit
import SubstrateTypes
import QueueKit
import GeniusLocusKitTestSupport
@testable import GeniusLocusKit

// MARK: - Write instant on the encode queue

/// Provisions a durable GLK estate in `dir` with the deterministic Corpus model.
/// Its queue and its vector store sit beside the estate file.
private func provisionDurableEstate(
    on kit: GeniusLocusKit, in dir: URL
) async throws -> (handle: EstateHandle, configuration: EstateConfiguration) {
    let url = dir.appendingPathComponent("estate.sqlite")
    let configuration = EstateConfiguration(estateID: UUID(), backend: .sqlite(url: url))
    let newDatabase = try newEstateDatabase(at: url)
    let storage = try SQLiteStorage(configuration: configuration)
    let params = EstateProvisionParams(
        estateName: "Write Instant Estate", kind: .glk, zoomWindowLow: 1, zoomWindowHigh: 10,
        frameworkProfile: "KnowledgeWork", syncMode: .none, lifetime: .ephemeral)
    let handle = try await kit.provision(
        newDatabase: newDatabase, storage: storage, owner: OwnerCredentials(ownerIdentifier: "write-instant-tests"),
        params: params, embeddingModels: [.deterministic], now: fixedReferenceTime)
    return (handle, configuration)
}

/// One durable estate whose encode drain is held by a foreign lease taken
/// before the mount. The estate's own worker never claims a job, so every job
/// its writes enqueue stays on `queue.sqlite` until the observer drains it.
private struct HeldEncodeEstate {
    let handle: EstateHandle
    let lease: DrainLease
    let observer: QueueKit

    static func provision(on kit: GeniusLocusKit, in dir: URL) async throws -> HeldEncodeEstate {
        let lease = DrainLease(directory: dir, stream: "encode", instanceToken: "write-instant-observer")
        // Infrastructure lease time, not the submittedAt instant under test. A
        // future heartbeat keeps the foreign lease fresh for the whole test.
        try #require(lease.tryAcquire(now: Date().addingTimeInterval(3600)))
        let (handle, configuration) = try await provisionDurableEstate(on: kit, in: dir)
        let queueConfiguration = try configuration.queueSibling(filename: "queue.sqlite")
        let queueStorage = try SQLiteStorage(configuration: queueConfiguration)
        try await PersistenceKitBackend.openSchema(on: queueStorage)
        return HeldEncodeEstate(
            handle: handle, lease: lease,
            observer: QueueKit(backend: PersistenceKitBackend(storage: queueStorage)))
    }

    /// The jobs on the encode stream, read through QueueKit's public drain.
    func encodeJobs(expecting count: Int) async throws -> [Job] {
        let drained = try await observer.drain(stream: StreamID(rawValue: "encode"), limit: count + 1)
        #expect(drained.count == count)
        return drained.map { $0.job }
    }

    /// Releases the foreign lease and closes the estate. Runs from `defer`, so
    /// the close is a task that finishes after the test body returns.
    func tearDown(_ kit: GeniusLocusKit) {
        lease.release()
        Task { try? await kit.close(handle) }
    }
}

/// The encode job a write enqueues is stamped with the instant of the write,
/// never with the filed date of the drawer it carries. Each test reads the jobs
/// back through the queue's own drain, so the stamp is observed where the drain
/// worker would read it. Ungated. The held-lease reindex tests end on the
/// sweep's one-second stall window, a bounded wall-clock wait and not a sleep.
/// The vector gate drains for real, bounded by `awaitEncodeDrain`'s 30 s cap.
@Suite("Write instant — encode jobs carry the write instant, not the filed date")
struct WriteInstantTests {

    /// 2027-01-15T08:00:00Z, the instant of every write in this suite.
    private static let writeInstant = Date(timeIntervalSince1970: 1_800_000_000)
    /// `writeInstant` in epoch milliseconds, the unit the queue's HLC stamp keeps.
    private static let writeInstantMillis: Int64 = 1_800_000_000_000
    /// 2020-01-01T00:00:00Z, the filed date of a drawer captured long ago.
    private static let filed2020 = Date(timeIntervalSince1970: 1_577_836_800)
    /// The `modelID` of the `.deterministic` Corpus provider (CorpusKit's
    /// `EmbeddingModel.makeProvider`).
    private static let deterministicModelID = "corpus-deterministic-v1"

    private static func frame(_ content: String, filedAt: Date? = nil) -> CaptureFrame {
        CaptureFrame(
            content: content, channel: .typed, room: "write-instant-tests",
            latticeAnchor: .udc("000"), addedBy: "write-instant-tests",
            embeddingModelID: "test-model-v1", captureDate: filedAt)
    }

    private static func scratchDirectory() throws -> URL {
        let dir = FileManager.default.temporaryDirectory
            .appendingPathComponent("glk-write-instant-\(UUID().uuidString)", isDirectory: true)
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        return dir
    }

    /// Batch-files one drawer filed in 2020. Batch capture skips the encode
    /// queue, so the drawer has no vector and no job, and is owed one.
    private static func fileOldDrawer(_ kit: GeniusLocusKit, _ handle: EstateHandle) async throws -> Drawer {
        let drawers = try await kit.captureBatch(
            handle, [frame("A drawer filed long ago.", filedAt: filed2020)], now: writeInstant)
        return try #require(drawers.first)
    }

    /// Reindexes at the write instant and returns the one job the sweep queued.
    /// Nothing drains under the held lease, so the sweep waits out its stall
    /// window and returns with the job still queued for the observer. The window
    /// is cut to one second from ten minutes. `retrainTail` is off, the import
    /// tail, so no full-corpus retrain runs.
    private static func reindexAndReadJob(
        _ kit: GeniusLocusKit, _ estate: HeldEncodeEstate, among: Set<String>?
    ) async throws -> Job {
        await kit.setReindexStallWindow(1)
        let queued = try await kit.reindexMissing(
            handle: estate.handle, now: writeInstant, retrainTail: false, among: among)
        #expect(queued == 1)
        let jobs = try await estate.encodeJobs(expecting: 1)
        return try #require(jobs.first)
    }

    @Test("a regular capture stamps its encode job with the write instant")
    func regularCaptureStampsTheWriteInstant() async throws {
        let dir = try Self.scratchDirectory()
        defer { try? FileManager.default.removeItem(at: dir) }
        let kit = GeniusLocusKit()
        let estate = try await HeldEncodeEstate.provision(on: kit, in: dir)
        defer { estate.tearDown(kit) }

        let drawer = try await kit.capture(
            estate.handle, Self.frame("A drawer captured through the regular path."),
            mode: .regular, now: Self.writeInstant)

        let jobs = try await estate.encodeJobs(expecting: 1)
        let job = try #require(jobs.first)
        let decoded = try JSONDecoder().decode(ContentIndexJob.self, from: job.payload)
        #expect(decoded.contentID == drawer.id)
        #expect(job.submittedAt.physicalTime == Self.writeInstantMillis)
    }

    /// The mode-aware `.regular` capture stamps the caller's `now` as the row's
    /// `filedAt`, returned and persisted. An in-memory estate keeps it fast:
    /// the row's clock, not the encode queue, is under test here.
    @Test("a regular capture stamps its row with the write instant")
    func regularCaptureStampsCallerInstant() async throws {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "write-instant-tests")
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: Self.writeInstant)
        let handle = try await kit.open(storage: storage, owner: owner, now: Self.writeInstant)
        defer { Task { try? await kit.close(handle) } }

        let drawer = try await kit.capture(
            handle, Self.frame("A row whose filing clock is the caller's."),
            mode: .regular, now: Self.writeInstant)
        #expect(drawer.filedAt == Self.writeInstant)
        let stored = try #require(try await kit.allDrawers(in: handle).first { $0.id == drawer.id })
        #expect(stored.filedAt == Self.writeInstant)
    }

    // slow: about 5.3 s measured. The held lease means nothing drains, so the
    // sweep returns only after its one-second stall window. The rest is estate
    // provisioning, which takes about 4 s on its own (see the regular capture test).
    @Test("a scoped reindex stamps the write instant on a drawer filed in 2020")
    func scopedReindexStampsTheWriteInstant() async throws {
        let dir = try Self.scratchDirectory()
        defer { try? FileManager.default.removeItem(at: dir) }
        let kit = GeniusLocusKit()
        let estate = try await HeldEncodeEstate.provision(on: kit, in: dir)
        defer { estate.tearDown(kit) }

        let drawer = try await Self.fileOldDrawer(kit, estate.handle)
        let job = try await Self.reindexAndReadJob(kit, estate, among: Set([drawer.id]))

        let decoded = try JSONDecoder().decode(ContentIndexJob.self, from: job.payload)
        #expect(decoded.contentID == drawer.id)
        #expect(job.submittedAt.physicalTime == Self.writeInstantMillis)
    }

    // slow: about 5.3 s measured, for the same reasons as the scoped reindex test
    // above: the one-second stall window plus estate provisioning.
    @Test("an unscoped reindex stamps the write instant on a drawer filed in 2020")
    func unscopedReindexStampsTheWriteInstant() async throws {
        let dir = try Self.scratchDirectory()
        defer { try? FileManager.default.removeItem(at: dir) }
        let kit = GeniusLocusKit()
        let estate = try await HeldEncodeEstate.provision(on: kit, in: dir)
        defer { estate.tearDown(kit) }

        let drawer = try await Self.fileOldDrawer(kit, estate.handle)
        let job = try await Self.reindexAndReadJob(kit, estate, among: nil)

        let decoded = try JSONDecoder().decode(ContentIndexJob.self, from: job.payload)
        #expect(decoded.contentID == drawer.id)
        #expect(job.submittedAt.physicalTime == Self.writeInstantMillis)
    }

    // slow: about 6.2 s measured. Two held-lease estates are provisioned, and
    // each job is read back through its own observer. The split between the two
    // is not measured separately.
    @Test("a mirrored capture stamps one write instant on the job in each estate")
    func mirroredCaptureStampsTheWriteInstantInBothEstates() async throws {
        let sourceDir = try Self.scratchDirectory()
        let targetDir = try Self.scratchDirectory()
        defer { try? FileManager.default.removeItem(at: sourceDir) }
        defer { try? FileManager.default.removeItem(at: targetDir) }
        let kit = GeniusLocusKit()
        let source = try await HeldEncodeEstate.provision(on: kit, in: sourceDir)
        let target = try await HeldEncodeEstate.provision(on: kit, in: targetDir)
        defer { source.tearDown(kit) }
        defer { target.tearDown(kit) }

        let run = try await kit.runParallel(
            source: source.handle, target: target.handle, mode: .mirrorBoth)
        let drawer = try await run.capture(
            Self.frame("A drawer captured through the mirrored run."), now: Self.writeInstant)

        let sourceJobs = try await source.encodeJobs(expecting: 1)
        let targetJobs = try await target.encodeJobs(expecting: 1)
        #expect(sourceJobs.map { $0.submittedAt.physicalTime } == [Self.writeInstantMillis])
        #expect(targetJobs.map { $0.submittedAt.physicalTime } == [Self.writeInstantMillis])
        let targetJob = try #require(targetJobs.first)
        let decoded = try JSONDecoder().decode(ContentIndexJob.self, from: targetJob.payload)
        #expect(decoded.contentID == drawer.id)
    }

    @Test("a drain files a reindexed 2020 drawer's Corpus vectors at its filed date")
    func drainedVectorsKeepTheFiledDate() async throws {
        let dir = try Self.scratchDirectory()
        defer { try? FileManager.default.removeItem(at: dir) }
        let kit = GeniusLocusKit()
        // No held lease: the estate's own drain worker embeds the job for real.
        let (handle, _) = try await provisionDurableEstate(on: kit, in: dir)
        defer { Task { try? await kit.close(handle) } }

        let drawer = try await Self.fileOldDrawer(kit, handle)
        let queued = try await kit.reindexMissing(
            handle: handle, now: Self.writeInstant, retrainTail: false, among: Set([drawer.id]))
        #expect(queued == 1)
        try await kit.awaitEncodeDrain(for: handle)

        // Only the deterministic Corpus model's rows are read. The shared store
        // also holds GLK's structural rider rows, filed at wall-clock time, which
        // this gate does not judge.
        let store = try #require(await kit.registeredVectorStore(for: handle))
        let rows = try await store.vectors(forItemID: drawer.id)
            .filter { $0.modelID == Self.deterministicModelID }
        try #require(!rows.isEmpty)
        #expect(rows.allSatisfy { $0.filedAt == Self.filed2020 })
    }
}
