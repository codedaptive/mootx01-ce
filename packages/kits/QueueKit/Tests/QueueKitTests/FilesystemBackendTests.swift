// FilesystemBackendTests.swift
//
// Covers the FilesystemBackend's side of QUEUEKIT_SPEC I-2, I-3, B-1 to B-7
// — the Swift port of the Filesystem backend.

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
@testable import QueueKit
import QueueKitSharedTestSupport

@Suite("FilesystemBackend (QUEUEKIT_SPEC I-2, I-3, B-1 to B-7)")
final class FilesystemBackendTests {

    let root: URL

    init() throws {
        root = try makeQueueRoot()
    }

    deinit {
        try? FileManager.default.removeItem(at: root)
    }

    @Test func maildirInitCreatesFourDirs() throws {
        _ = try makeFilesystemKit(root: root)
        for sub in ["tmp", "new", "cur", "done"] {
            var isDir: ObjCBool = false
            let p = root.appendingPathComponent(sub).path
            #expect(FileManager.default.fileExists(
                atPath: p, isDirectory: &isDir))
            #expect(isDir.boolValue)
        }
    }

    @Test func sendThenDrainRoundTrip() async throws {
        let kit = try makeFilesystemKit(root: root)
        let job = Job(
            id: JobID.generate(),
            streamID: StreamID(rawValue: "stream-a"),
            submittedAt: HLC(physicalTime: 1, logicalCount: 0, nodeID: 1),
            priority: 50,
            payload: Data("hello".utf8),
            extensions: ["k": .string("v")])
        try await kit.send(job)
        let claimed = try await kit.drain(limit: 100_000)
        #expect(claimed.count == 1)
        #expect(claimed[0].job.id == job.id)
        #expect(claimed[0].job.extensions == job.extensions)
    }

    @Test func reclaimInFlightMovesCurBackToNew() async throws {
        // Crash-recovery: a job claimed (new → cur) by a process that exits before
        // completing it must be re-drivable after restart. reclaimInFlight() moves
        // it cur → new so the next drain returns it.
        let fs = try FilesystemBackend(root: root, hlcGenerator: HLCGenerator(nodeID: 1))
        let job = Job(
            id: JobID.generate(),
            streamID: StreamID(rawValue: "recover"),
            submittedAt: HLC(physicalTime: 1, logicalCount: 0, nodeID: 1),
            priority: 50, payload: Data("recover-me".utf8), extensions: [:])
        try await fs.write(job)
        // Claim it — simulates an in-flight job at crash time.
        let claimed = try await fs.drainAvailable(limit: 100_000)
        #expect(claimed.count == 1)
        #expect(filesIn(root, "cur").count == 1)
        #expect(filesIn(root, "new").count == 0)
        // Restart recovery.
        let reclaimed = try await fs.reclaimInFlight()
        #expect(reclaimed == 1)
        #expect(filesIn(root, "new").count == 1)
        #expect(filesIn(root, "cur").count == 0)
        // The reclaimed job is re-drivable.
        let again = try await fs.drainAvailable(limit: 100_000)
        #expect(again.count == 1)
        #expect(again[0].job.id == job.id)
        // The re-drained job is in cur again; reclaim returns it.
        let none = try await fs.reclaimInFlight()
        #expect(none == 1)
    }

    @Test func transitionsAreAtomic() async throws {
        let kit = try makeFilesystemKit(root: root)
        let job = Job(
            id: JobID.generate(),
            streamID: StreamID(rawValue: "x"),
            submittedAt: HLC(physicalTime: 2, logicalCount: 0, nodeID: 1),
            priority: 50, payload: Data(),
            extensions: [:])
        try await kit.send(job)
        #expect(filesIn(root, "new").count == 1)
        #expect(filesIn(root, "cur").count == 0)
        let claimed = try await kit.drain(limit: 100_000)
        #expect(claimed.count == 1)
        #expect(filesIn(root, "new").count == 0)
        #expect(filesIn(root, "cur").count == 1)
        try await kit.reply(
            to: job.id, status: .done, artifacts: [])
        #expect(filesIn(root, "cur").count == 0)
        let done = filesIn(root, "done")
        #expect(done.contains { $0.hasSuffix(".signal") })
    }

    @Test func signalWrittenBeforeJobMoved() async throws {
        let kit = try makeFilesystemKit(root: root)
        let job = Job(
            id: JobID.generate(),
            streamID: StreamID(rawValue: "x"),
            submittedAt: HLC(physicalTime: 3, logicalCount: 0, nodeID: 1),
            priority: 50, payload: Data(),
            extensions: [:])
        try await kit.send(job)
        _ = try await kit.drain(limit: 100_000)
        try await kit.reply(
            to: job.id, status: .done, artifacts: [])
        let signalPath = root.appendingPathComponent(
            "done/\(job.id.rawValue).signal").path
        #expect(FileManager.default.fileExists(atPath: signalPath))
    }

    @Test func replyRejectsNonTerminalStatus() async throws {
        let kit = try makeFilesystemKit(root: root)
        let job = Job(
            id: JobID.generate(),
            streamID: StreamID(rawValue: "x"),
            submittedAt: HLC(physicalTime: 4, logicalCount: 0, nodeID: 1),
            priority: 50, payload: Data(), extensions: [:])
        try await kit.send(job)
        _ = try await kit.drain(limit: 100_000)
        do {
            try await kit.reply(
                to: job.id, status: .running, artifacts: [])
            Issue.record("expected throw")
        } catch QueueError.invalidTerminalStatus {
        }
    }

    @Test func replyJobNotFound() async throws {
        let kit = try makeFilesystemKit(root: root)
        do {
            try await kit.reply(
                to: JobID(rawValue: "deadbeef000000000000000000000000"),
                status: .done, artifacts: [])
            Issue.record("expected throw")
        } catch QueueError.jobNotFound {
        }
    }

    @Test func staleTmpCleanup() async throws {
        _ = try makeFilesystemKit(root: root)
        let stale = root.appendingPathComponent("tmp/stale-file").path
        FileManager.default.createFile(
            atPath: stale, contents: Data("stale".utf8))
        let ancient = Date(timeIntervalSinceNow: -10 * 60)
        try FileManager.default.setAttributes(
            [.modificationDate: ancient],
            ofItemAtPath: stale)
        _ = try makeFilesystemKit(root: root)
        #expect(!FileManager.default.fileExists(atPath: stale))
    }

    @Test func drainOnEmpty() async throws {
        let kit = try makeFilesystemKit(root: root)
        let claimed = try await kit.drain(limit: 100_000)
        #expect(claimed.isEmpty)
    }

    @Test func hlcOrderInDrain() async throws {
        let kit = try makeFilesystemKit(root: root)
        let later = Job(
            id: JobID(rawValue: "bb" + String(repeating: "0", count: 30)),
            streamID: StreamID(rawValue: "x"),
            submittedAt: HLC(physicalTime: 200, logicalCount: 0, nodeID: 1),
            priority: 50, payload: Data(), extensions: [:])
        let earlier = Job(
            id: JobID(rawValue: "aa" + String(repeating: "0", count: 30)),
            streamID: StreamID(rawValue: "x"),
            submittedAt: HLC(physicalTime: 100, logicalCount: 0, nodeID: 1),
            priority: 50, payload: Data(), extensions: [:])
        try await kit.send(later)
        try await kit.send(earlier)
        let claimed = try await kit.drain(limit: 100_000)
        #expect(claimed.count == 2)
        #expect(claimed[0].job.submittedAt.physicalTime == 100)
        #expect(claimed[1].job.submittedAt.physicalTime == 200)
    }

    // MARK: - pendingCount()

    @Test func pendingCountOnEmptyQueue() async throws {
        let kit = try makeFilesystemKit(root: root)
        #expect(try await kit.backend.pendingCount() == 0)
    }

    @Test func pendingCountReflectsSentJobs() async throws {
        let kit = try makeFilesystemKit(root: root)
        let j1 = Job(id: JobID.generate(), streamID: StreamID(rawValue: "s"),
                     submittedAt: HLC(physicalTime: 1, logicalCount: 0, nodeID: 1),
                     priority: 50, payload: Data(), extensions: [:])
        let j2 = Job(id: JobID.generate(), streamID: StreamID(rawValue: "s"),
                     submittedAt: HLC(physicalTime: 2, logicalCount: 0, nodeID: 1),
                     priority: 50, payload: Data(), extensions: [:])
        try await kit.send(j1)
        try await kit.send(j2)
        #expect(try await kit.backend.pendingCount() == 2)
    }

    @Test func pendingCountDropsToZeroAfterDrain() async throws {
        let kit = try makeFilesystemKit(root: root)
        let job = Job(id: JobID.generate(), streamID: StreamID(rawValue: "s"),
                      submittedAt: HLC(physicalTime: 1, logicalCount: 0, nodeID: 1),
                      priority: 50, payload: Data(), extensions: [:])
        try await kit.send(job)
        #expect(try await kit.backend.pendingCount() == 1)
        _ = try await kit.drain(limit: 100_000)
        #expect(try await kit.backend.pendingCount() == 0)
    }

    // ──────────────────────────────────────────────────────────────────────
    // File-mode verification
    // ──────────────────────────────────────────────────────────────────────

    /// Queue files must be created with mode 0600 (owner read/write only).
    /// Queue files carry encoded job payloads that may include sensitive
    /// estate content, so world-readable (0644) permissions are a
    /// defense-in-depth failure. This test sends one job and verifies that
    /// the resulting file in the `new/` maildir slot has exactly mode 0600.
    ///
    /// Note: this test is Unix-only; Windows has no equivalent octal
    /// permission model. The `#if canImport(Darwin)` guard ensures
    /// it is only compiled and run on Apple platforms.
    #if canImport(Darwin)
    @Test func queueFilesCreatedWithMode0600() async throws {
        let kit = try makeFilesystemKit(root: root)
        let job = Job(
            id: JobID.generate(),
            streamID: StreamID(rawValue: "mode-check"),
            submittedAt: HLC(physicalTime: 1, logicalCount: 0, nodeID: 1),
            priority: 50,
            payload: Data("mode-test".utf8),
            extensions: [:])
        try await kit.send(job)

        let newDir = root.appendingPathComponent("new").path
        let names = (try FileManager.default.contentsOfDirectory(atPath: newDir))
        #expect(names.count == 1, "Expected exactly one file in new/ after send")
        guard let name = names.first else { return }

        let filePath = (newDir as NSString).appendingPathComponent(name)
        var st = stat()
        let rc = stat(filePath, &st)
        #expect(rc == 0, "stat(\(filePath)) failed: \(errno)")
        let mode = st.st_mode & 0o7777
        #expect(
            mode == 0o600,
            "Queue file mode was \(String(mode, radix: 8)) — expected 0600 (owner r/w only)"
        )
    }
    #endif

    // MARK: - Identifier validation

    @Test func rejectsDotDotStreamID() async throws {
        let fs = try FilesystemBackend(
            root: root, hlcGenerator: HLCGenerator(nodeID: 1))
        let job = namedJob(stream: "..", id: JobID.generate().rawValue)
        await #expect(throws: QueueError.self) {
            try await fs.write(job)
        }
    }

    @Test func rejectsDotDotJobID() async throws {
        let fs = try FilesystemBackend(
            root: root, hlcGenerator: HLCGenerator(nodeID: 1))
        let job = namedJob(
            stream: "encode", id: "..")
        await #expect(throws: QueueError.self) {
            try await fs.write(job)
        }
    }

    @Test func rejectsForwardSlashInStreamID() async throws {
        let fs = try FilesystemBackend(
            root: root, hlcGenerator: HLCGenerator(nodeID: 1))
        let job = namedJob(stream: "evil/stream", id: JobID.generate().rawValue)
        await #expect(throws: QueueError.self) {
            try await fs.write(job)
        }
    }

    @Test func rejectsBackslashInJobID() async throws {
        let fs = try FilesystemBackend(
            root: root, hlcGenerator: HLCGenerator(nodeID: 1))
        let job = namedJob(
            stream: "encode", id: "bad\\id")
        await #expect(throws: QueueError.self) {
            try await fs.write(job)
        }
    }

    @Test func rejectsAbsolutePathAsStreamID() async throws {
        let fs = try FilesystemBackend(
            root: root, hlcGenerator: HLCGenerator(nodeID: 1))
        let job = namedJob(stream: "/etc/passwd", id: JobID.generate().rawValue)
        await #expect(throws: QueueError.self) {
            try await fs.write(job)
        }
    }

    @Test func rejectsControlCharacterInJobID() async throws {
        let fs = try FilesystemBackend(
            root: root, hlcGenerator: HLCGenerator(nodeID: 1))
        let job = namedJob(
            stream: "encode", id: "bad\u{01}id")
        await #expect(throws: QueueError.self) {
            try await fs.write(job)
        }
    }

    @Test func acceptsLegitimateIdentifiers() async throws {
        // Hex job ids and kebab-case stream names must not be rejected.
        let fs = try FilesystemBackend(
            root: root, hlcGenerator: HLCGenerator(nodeID: 1))
        let job = namedJob(
            stream: "encode-corpus",
            id: JobID.generate().rawValue)
        // Must not throw — legitimate identifiers pass through cleanly.
        try await fs.write(job)
        let claimed = try await fs.drainAvailable(limit: 100_000)
        #expect(claimed.count == 1)
    }

    @Test func rejectsDotDotJobIDOnComplete() async throws {
        // Validation in complete() prevents a bad job id from reaching
        // the signal file path construction in done/.
        let fs = try FilesystemBackend(
            root: root, hlcGenerator: HLCGenerator(nodeID: 1))
        await #expect(throws: QueueError.self) {
            try await fs.complete(
                JobID(rawValue: ".."),
                status: .done, artifacts: [])
        }
    }

    @Test func rejectsForwardSlashJobIDOnComplete() async throws {
        let fs = try FilesystemBackend(
            root: root, hlcGenerator: HLCGenerator(nodeID: 1))
        await #expect(throws: QueueError.self) {
            try await fs.complete(
                JobID(rawValue: "a/b"),
                status: .done, artifacts: [])
        }
    }
}
