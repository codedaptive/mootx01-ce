// PurgeCompletedTests.swift
//
// Covers `purgeCompleted(stream:submittedBefore:limit:)` (QUEUEKIT_SPEC B-10;
// rulings R-321 and S-301). A purge removes at most `limit` done jobs of one
// stream whose submit HLC physical time is before the cutoff, oldest submit
// HLC first, and returns how many it removed. It never touches new or cur
// jobs, other streams, or checkpoint rows. On the filesystem a done job is a
// done/ file that decodes as a Job and has its done/<jobID>.signal; files
// without a signal and signals whose job is still in cur/ stay.
//
// The vectors are shared with the Rust and Python twins: P = 1_700_000_000_000,
// streams "s" and "t", cutoff P + 5 ms.

import Testing
import Foundation
import SubstrateTypes
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
//
// Substrate primitives (SimHash, Hamming, HLC, and the rest) live in
// SubstrateTypes, SubstrateKernel, and SubstrateML. The inventory is in
// docs/engineering/HARNESS_REFERENCE.md.
// ─────────────────────────────────────────────────────────────────
import QueueKitSharedTestSupport
@testable import QueueKit

/// The shared purge vectors and the backend-neutral scenarios, run against
/// every backend (the PostgreSQL suite runs `removesTheOldestDoneJobs` too).
enum PurgeScenario {
    static let p: Int64 = 1_700_000_000_000
    static let s = StreamID(rawValue: "s")
    static let t = StreamID(rawValue: "t")
    static let cutoff = Date(timeIntervalSince1970: TimeInterval(p + 5) / 1000)

    /// A job submitted at HLC physical time P + `offset`, logical `logical`
    /// (0 unless given), node `node` (1 unless given).
    static func job(
        _ id: String, _ stream: StreamID = s, at offset: Int64, logical: Int32 = 0, node: Int32 = 1
    ) -> Job {
        Job(
            id: JobID(rawValue: id),
            streamID: stream,
            submittedAt: HLC(physicalTime: p + offset, logicalCount: logical, nodeID: node),
            priority: 50,
            payload: Data(),
            extensions: [:])
    }

    /// Five done jobs on s: three before the cutoff, one at it, one after.
    static let five = [job("a", at: 1), job("b", at: 2), job("c", at: 3), job("d", at: 5), job("g", at: 9)]

    /// Write, drain and complete each job as done.
    static func makeDone(_ jobs: [Job], on backend: any QueueBackend) async throws {
        for job in jobs { try await backend.write(job) }
        let drained = try await backend.drainAvailable(limit: 100)
        #expect(drained.count == jobs.count, "every job is claimed before it is completed")
        for job in jobs { try await backend.complete(job.id, status: .done, artifacts: []) }
    }

    /// The ids of the done jobs of `stream`, in the backend's listing order.
    static func doneIDs(_ backend: any QueueBackend, _ stream: StreamID = s) async throws -> [String] {
        try await backend.completed(streamID: stream).map(\.id.rawValue)
    }

    /// Scenario 1: one purge removes exactly the done jobs submitted before
    /// the cutoff (a, b, c); d (at the cutoff) and g stay.
    static func removesTheOldestDoneJobs(_ backend: any QueueBackend) async throws {
        try await makeDone(five, on: backend)
        #expect(try await backend.purgeCompleted(stream: s, submittedBefore: cutoff, limit: 10) == 3)
        #expect(try await doneIDs(backend) == ["d", "g"])
    }

    /// Scenario 2: the limit bounds each purge, oldest first; limit 0 removes
    /// nothing; a repeated purge finds nothing more to remove.
    static func boundedAndIdempotent(_ backend: any QueueBackend) async throws {
        try await makeDone(five, on: backend)
        #expect(try await backend.purgeCompleted(stream: s, submittedBefore: cutoff, limit: 2) == 2)
        #expect(try await doneIDs(backend) == ["c", "d", "g"], "the two oldest go first")
        #expect(try await backend.purgeCompleted(stream: s, submittedBefore: cutoff, limit: 0) == 0)
        #expect(try await doneIDs(backend) == ["c", "d", "g"], "limit 0 removes nothing")
        #expect(try await backend.purgeCompleted(stream: s, submittedBefore: cutoff, limit: 2) == 1)
        #expect(try await backend.purgeCompleted(stream: s, submittedBefore: cutoff, limit: 2) == 0)
        #expect(try await doneIDs(backend) == ["d", "g"])
    }

    /// Scenario 3: a done job on another stream, a cur job and a new job of
    /// the purged stream, all before the cutoff, survive the purge.
    static func sparesNewCurAndOtherStreams(_ backend: any QueueBackend) async throws {
        try await makeDone([job("a", at: 1), job("x", t, at: 1)], on: backend)
        let f = job("f", at: 0)
        try await backend.write(f)
        #expect(try await backend.drainAvailable(stream: s, limit: 10).map(\.job.id) == [f.id])
        try await backend.write(job("e", at: 0))
        #expect(try await backend.purgeCompleted(stream: s, submittedBefore: cutoff, limit: 10) == 1)
        #expect(try await doneIDs(backend).isEmpty)
        #expect(try await doneIDs(backend, t) == ["x"], "another stream's done job stays")
        #expect(try await backend.pendingCount(stream: s) == 1, "the new job stays")
        #expect(try await backend.inFlight().map(\.id) == [f.id], "the cur job stays")
    }

    /// Ordering scenario: three done jobs share physical time P + 1, so the
    /// purge order falls to the logical count, then the node (full submit HLC
    /// order): h3 (logical 0, node 1), h2 (logical 0, node 2), h1 (logical 1,
    /// node 1). Each limit-1 purge takes the next in that order.
    static func ordersTiedSubmitTimes(_ backend: any QueueBackend) async throws {
        try await makeDone([
            job("h1", at: 1, logical: 1, node: 1),
            job("h2", at: 1, logical: 0, node: 2),
            job("h3", at: 1, logical: 0, node: 1),
        ], on: backend)
        #expect(try await backend.purgeCompleted(stream: s, submittedBefore: cutoff, limit: 1) == 1)
        #expect(try await doneIDs(backend) == ["h2", "h1"], "the lowest logical count and node goes first")
        #expect(try await backend.purgeCompleted(stream: s, submittedBefore: cutoff, limit: 1) == 1)
        #expect(try await doneIDs(backend) == ["h1"], "on a logical tie the lower node goes first")
        #expect(try await backend.purgeCompleted(stream: s, submittedBefore: cutoff, limit: 1) == 1)
        #expect(try await doneIDs(backend).isEmpty)
        #expect(try await backend.purgeCompleted(stream: s, submittedBefore: cutoff, limit: 1) == 0)
    }
}

@Suite("purgeCompleted (QUEUEKIT_SPEC B-10)")
final class PurgeCompletedTests {

    let root: URL

    init() throws {
        root = try makeQueueRoot()
    }

    deinit {
        try? FileManager.default.removeItem(at: root)
    }

    // MARK: - FilesystemBackend

    @Test func filesystemPurgeRemovesTheOldestDoneJobsBeforeTheCutoff() async throws {
        let fs = try makeFilesystemBackend(root: root)
        try await PurgeScenario.removesTheOldestDoneJobs(fs)
        let done = filesIn(root, "done")
        for job in PurgeScenario.five {
            let kept = job.id.rawValue == "d" || job.id.rawValue == "g"
            #expect(done.contains(WireFormat.filename(for: job)) == kept, "job file of \(job.id.rawValue)")
            #expect(done.contains("\(job.id.rawValue).signal") == kept, "signal of \(job.id.rawValue)")
        }
    }

    @Test func filesystemPurgeIsBoundedAndIdempotent() async throws {
        try await PurgeScenario.boundedAndIdempotent(try makeFilesystemBackend(root: root))
    }

    @Test func filesystemPurgeSparesNewCurAndOtherStreams() async throws {
        try await PurgeScenario.sparesNewCurAndOtherStreams(try makeFilesystemBackend(root: root))
    }

    @Test func filesystemPurgeSparesUnsignalledAndRefusedFilesAndOrphanSignals() async throws {
        let fs = try makeFilesystemBackend(root: root)
        try await PurgeScenario.makeDone([PurgeScenario.job("a", at: 1)], on: fs)
        let doneDir = root.appendingPathComponent("done")

        let garbage = "garbage-refused"
        try Data([0xFF, 0x00, 0x7B]).write(to: doneDir.appendingPathComponent(garbage))

        let u = PurgeScenario.job("u", at: 1)
        try WireFormat.encoder.encode(u).write(to: doneDir.appendingPathComponent(WireFormat.filename(for: u)))

        let o = PurgeScenario.job("o", at: 1)
        try await fs.write(o)
        #expect(try await fs.drainAvailable(limit: 10).map(\.job.id) == [o.id])
        let signal = SignalFile(
            jobID: o.id, status: .done, artifacts: [],
            completedAt: HLC(physicalTime: PurgeScenario.p + 1, logicalCount: 0, nodeID: 1))
        try WireFormat.encoder.encode(signal).write(to: doneDir.appendingPathComponent("o.signal"))

        #expect(try await fs.purgeCompleted(stream: PurgeScenario.s, submittedBefore: PurgeScenario.cutoff, limit: 10) == 1)
        let done = filesIn(root, "done")
        #expect(!done.contains(WireFormat.filename(for: PurgeScenario.job("a", at: 1))), "the signalled job is purged")
        #expect(!done.contains("a.signal"))
        #expect(done.contains(garbage), "an undecodable refused file stays")
        #expect(done.contains(WireFormat.filename(for: u)), "a job file with no signal stays")
        #expect(done.contains("o.signal"), "a signal whose job is in cur/ stays")
        #expect(filesIn(root, "cur") == [WireFormat.filename(for: o)], "the cur job stays")
    }

    @Test func filesystemPurgeOrdersTiedSubmitTimesByLogicalCountThenNode() async throws {
        try await PurgeScenario.ordersTiedSubmitTimes(try makeFilesystemBackend(root: root))
    }

    @Test func filesystemPurgeDoesNotCountAJobFileAConcurrentPurgerRemoved() async throws {
        let fs = try makeFilesystemBackend(root: root)
        let a = PurgeScenario.job("a", at: 1), b = PurgeScenario.job("b", at: 2)
        try await PurgeScenario.makeDone([a, b], on: fs)
        let doneDir = root.appendingPathComponent("done")
        let aName = WireFormat.filename(for: a)
        let removed = try await FilesystemBackend.$beforePurgeUnlink.withValue({ jobFilePath in
            guard URL(fileURLWithPath: jobFilePath).lastPathComponent == aName else { return }
            #expect(unlink(doneDir.appendingPathComponent(aName).path) == 0)
            #expect(unlink(doneDir.appendingPathComponent("a.signal").path) == 0)
        }) {
            try await fs.purgeCompleted(stream: PurgeScenario.s, submittedBefore: PurgeScenario.cutoff, limit: 10)
        }
        #expect(removed == 1, "only b was removed by this purge")
        #expect(try await PurgeScenario.doneIDs(fs).isEmpty)
        #expect(filesIn(root, "done").isEmpty, "no file or signal of a or b remains")
    }

    @Test(.disabled(if: geteuid() == 0, "root ignores the mode bits"))
    func filesystemPurgeSurfacesAnUnlinkFailureAfterAPartialRemoval() async throws {
        let fs = try makeFilesystemBackend(root: root)
        let a = PurgeScenario.job("a", at: 1), b = PurgeScenario.job("b", at: 2)
        try await PurgeScenario.makeDone([a, b], on: fs)
        let bName = WireFormat.filename(for: b)
        defer { chmod(doneDir.path, 0o755) }
        let dir = doneDir, syncs = SyncLog()
        await expectWriteFailedEACCES {
            _ = try await self.purge(fs, syncs: syncs) { path in
                guard Self.name(path) == bName else { return }
                #expect(chmod(dir.path, 0o555) == 0)
            }
        }
        #expect(chmod(doneDir.path, 0o755) == 0)
        #expect(try [doneInode()] == syncs.inodes, "one sync on done/ after the partial removal")
        #expect(try await PurgeScenario.doneIDs(fs) == ["b"])
        let done = filesIn(root, "done")
        #expect(done.contains("b.signal"), "b's signal remains")
        #expect(!done.contains(WireFormat.filename(for: a)), "a's job file is gone")
        #expect(!done.contains("a.signal"), "a's signal is gone")
    }

    @Test func filesystemPurgeSyncsDoneOnceWhenItRemovesJobs() async throws {
        let fs = try makeFilesystemBackend(root: root)
        try await PurgeScenario.makeDone([PurgeScenario.job("a", at: 1), PurgeScenario.job("b", at: 2)], on: fs)
        let syncs = SyncLog()
        #expect(try await purge(fs, syncs: syncs) == 2)
        #expect(try [doneInode()] == syncs.inodes, "one sync, on done/")
    }

    @Test func filesystemPurgeDoesNotSyncWhenAConcurrentPurgerRemovedEverything() async throws {
        let fs = try makeFilesystemBackend(root: root)
        let a = PurgeScenario.job("a", at: 1), b = PurgeScenario.job("b", at: 2)
        try await PurgeScenario.makeDone([a, b], on: fs)
        let aName = WireFormat.filename(for: a)
        let others = [aName, "a.signal", WireFormat.filename(for: b), "b.signal"]
        let dir = doneDir, syncs = SyncLog()
        let removed = try await purge(fs, syncs: syncs) { path in
            guard Self.name(path) == aName else { return }
            for name in others { #expect(unlink(dir.appendingPathComponent(name).path) == 0) }
        }
        #expect(removed == 0)
        #expect(syncs.inodes.isEmpty, "nothing was unlinked, so nothing is synced")
        #expect(filesIn(root, "done").isEmpty)
    }

    @Test(.disabled(if: geteuid() == 0, "root ignores the mode bits"))
    func filesystemPurgeDoesNotSyncWhenTheFirstUnlinkFails() async throws {
        let fs = try makeFilesystemBackend(root: root)
        try await PurgeScenario.makeDone([PurgeScenario.job("a", at: 1), PurgeScenario.job("b", at: 2)], on: fs)
        defer { chmod(doneDir.path, 0o755) }
        #expect(chmod(doneDir.path, 0o555) == 0)
        let syncs = SyncLog()
        await expectWriteFailedEACCES { _ = try await self.purge(fs, syncs: syncs) }
        #expect(chmod(doneDir.path, 0o755) == 0)
        #expect(syncs.inodes.isEmpty)
        #expect(try await PurgeScenario.doneIDs(fs) == ["a", "b"])
    }

    @Test func filesystemPurgeCountsAJobWhoseSignalIsAlreadyGone() async throws {
        let fs = try makeFilesystemBackend(root: root)
        let a = PurgeScenario.job("a", at: 1)
        try await PurgeScenario.makeDone([a], on: fs)
        let aName = WireFormat.filename(for: a)
        let dir = doneDir, syncs = SyncLog()
        let removed = try await purge(fs, syncs: syncs) { path in
            guard Self.name(path) == aName else { return }
            #expect(unlink(dir.appendingPathComponent("a.signal").path) == 0)
        }
        #expect(removed == 1)
        #expect(!filesIn(root, "done").contains(aName), "a's job file is gone")
        #expect(try [doneInode()] == syncs.inodes, "one sync, on done/")
    }

    @Test(.disabled(if: geteuid() == 0, "root ignores the mode bits"))
    func filesystemPurgeSurfacesASignalUnlinkFailureAndStillSyncs() async throws {
        let fs = try makeFilesystemBackend(root: root)
        let a = PurgeScenario.job("a", at: 1)
        try await PurgeScenario.makeDone([a], on: fs)
        defer { chmod(doneDir.path, 0o755) }
        let dir = doneDir, syncs = SyncLog()
        await expectWriteFailedEACCES {
            _ = try await self.purge(fs, syncs: syncs) { path in
                guard Self.name(path) == "a.signal" else { return }
                #expect(chmod(dir.path, 0o555) == 0)
            }
        }
        #expect(chmod(doneDir.path, 0o755) == 0)
        let done = filesIn(root, "done")
        #expect(!done.contains(WireFormat.filename(for: a)), "a's job file is gone")
        #expect(done.contains("a.signal"), "a's signal remains")
        #expect(try [doneInode()] == syncs.inodes, "one sync, on done/")
    }

    @Test(.disabled(if: geteuid() == 0, "root ignores the mode bits"))
    func filesystemPurgeSurfacesADoneListingFailure() async throws {
        let fs = try makeFilesystemBackend(root: root)
        try await PurgeScenario.makeDone([PurgeScenario.job("a", at: 1)], on: fs)
        defer { chmod(doneDir.path, 0o755) }
        #expect(chmod(doneDir.path, 0o000) == 0)
        let thrown = await #expect(throws: QueueError.self) { _ = try await self.purge(fs, syncs: SyncLog()) }
        guard case .backendUnavailable? = thrown else {
            Issue.record("expected QueueError.backendUnavailable, got \(String(describing: thrown))")
            return
        }
    }

    @Test func filesystemPurgeOfAMissingDoneDirectoryRemovesNothing() async throws {
        let fs = try makeFilesystemBackend(root: root)
        try FileManager.default.removeItem(at: doneDir)
        #expect(try await purge(fs, syncs: SyncLog()) == 0)
    }

    @Test func filesystemPurgeSkipsAJobWhoseIdIsNotAPathComponent() async throws {
        let fs = try makeFilesystemBackend(root: root)
        let planted = doneDir.appendingPathComponent("planted-x-y")
        try WireFormat.encoder.encode(PurgeScenario.job("x/y", at: 1)).write(to: planted)
        let nested = doneDir.appendingPathComponent("x")
        try FileManager.default.createDirectory(at: nested, withIntermediateDirectories: false)
        let signal = nested.appendingPathComponent("y.signal")
        try Data("{}".utf8).write(to: signal)
        #expect(try await purge(fs, syncs: SyncLog()) == 0)
        #expect(FileManager.default.fileExists(atPath: planted.path), "the planted job file remains")
        #expect(FileManager.default.fileExists(atPath: signal.path), "done/x/y.signal remains")
    }

    // MARK: - PersistenceKitBackend (InMemory)

    @Test func persistenceKitPurgeRemovesTheOldestDoneJobsBeforeTheCutoff() async throws {
        try await PurgeScenario.removesTheOldestDoneJobs(try await makeInMemoryPersistenceKitBackend())
    }

    @Test func persistenceKitPurgeIsBoundedAndIdempotent() async throws {
        try await PurgeScenario.boundedAndIdempotent(try await makeInMemoryPersistenceKitBackend())
    }

    @Test func persistenceKitPurgeOrdersTiedSubmitTimesByLogicalCountThenNode() async throws {
        try await PurgeScenario.ordersTiedSubmitTimes(try await makeInMemoryPersistenceKitBackend())
    }

    /// 901 done jobs, one more than the 900-id delete chunk (InList.chunkSize,
    /// packages/kits/PersistenceKit/Sources/PersistenceKit/InListChunking.swift:26): one purge removes
    /// them all. Setup claims them in one session and retires that session in
    /// one call.
    // slow: 901 jobs is the floor: one more than the 900-id delete InList.chunkSize (packages/kits/PersistenceKit/Sources/PersistenceKit/InListChunking.swift:26), which this test exists to cross.
    // Its cost is PersistenceKit InMemory (copy-on-write snapshot, then touched table and index copied on first write, InMemoryStorage.swift:477,1559; linear IN-list checks per candidate row, PredicateEvaluator.swift:99), reported to that lane (QueueKit NOTE #9667).
    @Test func persistenceKitPurgeCrossesTheDeleteChunkBoundary() async throws {
        let backend = try await makeInMemoryPersistenceKitBackend()
        let jobs = (0..<901).map { PurgeScenario.job("j\($0)", at: 1 + Int64($0)) }
        #expect(try await backend.writeBatch(jobs) == 901)
        let drained = try await backend.drainAvailable(limit: 901)
        #expect(drained.count == 901)
        #expect(try await backend.completeSession(drained[0].sessionID, status: .done) == 901)
        let cutoff = Date(timeIntervalSince1970: TimeInterval(PurgeScenario.p + 2000) / 1000)
        #expect(try await backend.purgeCompleted(stream: PurgeScenario.s, submittedBefore: cutoff, limit: 901) == 901)
        #expect(try await PurgeScenario.doneIDs(backend).isEmpty)
    }

    /// Scenario 3, plus a checkpoint row on the purged stream stamped before
    /// the cutoff: the purge removes done rows only, so the checkpoint still
    /// reads back its payload.
    @Test func persistenceKitPurgeSparesNewCurOtherStreamsAndCheckpoints() async throws {
        let backend = try await makeInMemoryPersistenceKitBackend()
        let store = try QueueCheckpointStore(queue: QueueKit(backend: backend))
        let id = JobID(rawValue: "state"), payload = Data("cursor".utf8)
        #expect(try await store.compareAndSwap(
            id: id, stream: PurgeScenario.s, expected: nil, payload: payload,
            stamp: HLC(physicalTime: PurgeScenario.p + 1, logicalCount: 0, nodeID: 1)))
        try await PurgeScenario.sparesNewCurAndOtherStreams(backend)
        #expect(try await store.read(id: id, stream: PurgeScenario.s) == payload)
    }

    // MARK: - Facade and protocol default

    /// The facade forwards to the mounted backend's purge.
    @Test func facadePurgeCompletedRunsTheBackendPurge() async throws {
        let kit = try QueueKit(root: root, hlcGenerator: HLCGenerator(nodeID: 1))
        try await PurgeScenario.makeDone(
            [PurgeScenario.job("a", at: 1), PurgeScenario.job("b", at: 2)], on: kit.backend)
        #expect(try await kit.purgeCompleted(stream: PurgeScenario.s, submittedBefore: PurgeScenario.cutoff, limit: 10) == 2)
        #expect(try await kit.completed(streamID: PurgeScenario.s).isEmpty)
    }

    /// A conformer that does not implement the purge gets the protocol
    /// default, which removes nothing and answers 0.
    @Test func defaultPurgeCompletedRemovesNothing() async throws {
        let inner = try await makeInMemoryPersistenceKitBackend()
        try await PurgeScenario.makeDone([PurgeScenario.job("a", at: 1)], on: inner)
        let backend: any QueueBackend = ForwardingBackend(inner: inner)
        #expect(try await backend.purgeCompleted(stream: PurgeScenario.s, submittedBefore: PurgeScenario.cutoff, limit: 10) == 0)
        #expect(try await PurgeScenario.doneIDs(inner) == ["a"])
    }

    // MARK: - helpers

    private var doneDir: URL { root.appendingPathComponent("done") }

    /// The last path component of a seam path; the temp root can be spelled
    /// two ways, the file name cannot.
    private static func name(_ path: String) -> String {
        URL(fileURLWithPath: path).lastPathComponent
    }

    /// Purge s before the cutoff, limit 10, with both purge seams bound:
    /// `onUnlink` sees each path before its unlink; the sync helper records the
    /// inode of each descriptor it syncs in `syncs`, then runs the real fsync.
    /// The helper is the purge's sync, so a purge that skips it records none.
    private func purge(
        _ fs: FilesystemBackend, syncs: SyncLog, onUnlink: @escaping @Sendable (String) -> Void = { _ in }
    ) async throws -> Int {
        try await FilesystemBackend.$purgeDoneSync.withValue({ fd in
            var info = stat()
            #expect(fstat(fd, &info) == 0)
            syncs.append(UInt64(info.st_ino))
            return fsync(fd)
        }) {
            try await FilesystemBackend.$beforePurgeUnlink.withValue(onUnlink) {
                try await fs.purgeCompleted(stream: PurgeScenario.s, submittedBefore: PurgeScenario.cutoff, limit: 10)
            }
        }
    }

    /// Asserts `body` throws QueueError.writeFailed whose underlying error is
    /// the POSIX EACCES a read-only done/ gives.
    private func expectWriteFailedEACCES(
        sourceLocation: SourceLocation = #_sourceLocation, _ body: () async throws -> Void
    ) async {
        let thrown = await #expect(throws: QueueError.self, sourceLocation: sourceLocation) { try await body() }
        guard case .writeFailed(let underlying)? = thrown else {
            Issue.record("expected QueueError.writeFailed, got \(String(describing: thrown))", sourceLocation: sourceLocation)
            return
        }
        #expect((underlying as NSError).code == Int(EACCES), sourceLocation: sourceLocation)
    }

    /// The inode of done/, to match against the descriptors the purge synced.
    private func doneInode() throws -> UInt64 {
        var info = stat()
        guard stat(doneDir.path, &info) == 0 else {
            throw CocoaError(.fileReadNoSuchFile, userInfo: [NSFilePathErrorKey: doneDir.path])
        }
        return UInt64(info.st_ino)
    }
}

/// Records the inode of each directory the purge synced; shared across the
/// purge's awaits.
private final class SyncLog: @unchecked Sendable {
    // Guards `recorded`.
    private let lock = NSLock()
    private var recorded: [UInt64] = []

    func append(_ inode: UInt64) { lock.withLock { recorded.append(inode) } }

    /// The synced inodes, in call order.
    var inodes: [UInt64] { lock.withLock { recorded } }
}

/// Forwards the required QueueBackend members to a PersistenceKit backend and
/// implements no purge, so a purge through it runs the protocol default.
private struct ForwardingBackend: QueueBackend {
    let inner: PersistenceKitBackend

    func write(_ job: Job) async throws { try await inner.write(job) }
    func drainAvailable(limit: Int) async throws -> [(job: Job, sessionID: SessionID)] {
        try await inner.drainAvailable(limit: limit)
    }
    func drainAvailable(stream: StreamID, limit: Int) async throws -> [(job: Job, sessionID: SessionID)] {
        try await inner.drainAvailable(stream: stream, limit: limit)
    }
    func pendingCount() async throws -> Int { try await inner.pendingCount() }
    func watch(handler: @escaping @Sendable (Job, SessionID) async throws -> Void) async throws {
        try await inner.watch(handler: handler)
    }
    func complete(_ jobID: JobID, status: ObservationStatus, artifacts: [ArtifactRef]) async throws {
        try await inner.complete(jobID, status: status, artifacts: artifacts)
    }
    func inFlight() async throws -> [Job] { try await inner.inFlight() }
    func completed(streamID: StreamID?) async throws -> [Job] { try await inner.completed(streamID: streamID) }
}
