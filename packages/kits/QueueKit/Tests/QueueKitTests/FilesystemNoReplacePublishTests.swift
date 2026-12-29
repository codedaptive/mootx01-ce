// FilesystemNoReplacePublishTests.swift
//
// Covers the FilesystemBackend's no-replace publish. Every rename that puts a
// file into a maildir slot (new/, claim/, cur/, done/) refuses an existing
// destination: the call throws `QueueError.renameFailed` whose underlying error
// is the POSIX EEXIST, and neither file is replaced. The one exception is the
// B-6 refusal move (an undecodable file retired to done/): on collision the file
// stays where it is and the call does not throw.
//
// Each test seeds the destination by writing its bytes straight into the
// maildir, as a foreign writer would. It then checks the result of the operation
// and that the seeded bytes and the source bytes are both intact.
//
// SPEC: B-1 (write), I-2 (single occupancy), I-3 (two-step claim),
// B-4 (signal-before-move complete), B-6 (refused-file disposal).

import Testing
import Foundation
import SubstrateTypes
@testable import QueueKit
import QueueKitSharedTestSupport

@Suite("Filesystem no-replace publish (QUEUEKIT_SPEC B-1, I-2, I-3, B-4, B-6)")
final class FilesystemNoReplacePublishTests {

    let root: URL

    init() throws {
        root = try makeQueueRoot()
    }

    deinit {
        try? FileManager.default.removeItem(at: root)
    }

    // MARK: - T1: second write of a colliding file name

    @Test func secondWriteOfSameFileNameThrowsAndKeepsFirst() async throws {
        let fs = try makeFilesystemBackend(root: root)
        let first = namedJob(stream: "x", id: "a-b", payload: "first")
        let second = namedJob(stream: "x-a", id: "b", payload: "second")
        let name = WireFormat.filename(for: first)
        #expect(WireFormat.filename(for: second) == name)

        try await fs.write(first)
        let error = await thrownError { try await fs.write(second) }

        #expect(isEExistRenameFailure(error),
                "expected renameFailed(EEXIST), got \(String(describing: error))")
        #expect(filesIn(root, "new") == [name])
        let stored = job(in: "new", name)
        #expect(stored?.id == first.id)
        #expect(stored?.streamID == first.streamID)
        #expect(stored?.payload == first.payload)
        #expect(filesIn(root, "tmp").isEmpty)
    }

    // MARK: - T2: second batch write of a colliding file name

    @Test func secondWriteBatchOfSameFileNameThrowsAndKeepsFirst() async throws {
        let fs = try makeFilesystemBackend(root: root)
        let first = namedJob(stream: "x", id: "a-b", payload: "first")
        let second = namedJob(stream: "x-a", id: "b", payload: "second")
        let name = WireFormat.filename(for: first)
        #expect(WireFormat.filename(for: second) == name)

        try await fs.write(first)
        let error = await thrownError { _ = try await fs.writeBatch([second]) }

        #expect(isEExistRenameFailure(error),
                "expected renameFailed(EEXIST), got \(String(describing: error))")
        #expect(filesIn(root, "new") == [name])
        let stored = job(in: "new", name)
        #expect(stored?.id == first.id)
        #expect(stored?.streamID == first.streamID)
        #expect(stored?.payload == first.payload)
        #expect(filesIn(root, "tmp").isEmpty)
    }

    // MARK: - T3: duplicate signal through complete

    @Test func duplicateSignalPublishThrowsAndKeepsExistingSignal() async throws {
        let fs = try makeFilesystemBackend(root: root)
        let job = namedJob(stream: "s", id: "j", payload: "p")
        let name = WireFormat.filename(for: job)
        try await fs.write(job)
        let written = try #require(bytes("new", name))
        _ = try await fs.drainAvailable(limit: 10)
        try #require(filesIn(root, "cur") == [name])
        try seed("done", "j.signal", "occupant")

        let error = await thrownError {
            try await fs.complete(JobID(rawValue: "j"), status: .done, artifacts: [])
        }

        #expect(isEExistRenameFailure(error),
                "expected renameFailed(EEXIST), got \(String(describing: error))")
        #expect(text("done", "j.signal") == "occupant")
        #expect(bytes("cur", name) == written)
        #expect(filesIn(root, "tmp").contains("j.signal") == false)
    }

    // MARK: - T4: duplicate signal through completeBatch

    @Test func duplicateSignalPublishInCompleteBatchThrowsAndKeepsExistingSignal() async throws {
        let fs = try makeFilesystemBackend(root: root)
        let job = namedJob(stream: "s", id: "j", payload: "p")
        let name = WireFormat.filename(for: job)
        try await fs.write(job)
        let written = try #require(bytes("new", name))
        _ = try await fs.drainAvailable(limit: 10)
        try #require(filesIn(root, "cur") == [name])
        try seed("done", "j.signal", "occupant")

        let error = await thrownError {
            _ = try await fs.completeBatch([(jobID: JobID(rawValue: "j"), status: .done)])
        }

        #expect(isEExistRenameFailure(error),
                "expected renameFailed(EEXIST), got \(String(describing: error))")
        #expect(text("done", "j.signal") == "occupant")
        #expect(bytes("cur", name) == written)
        #expect(filesIn(root, "tmp").contains("j.signal") == false)
    }

    // MARK: - T5: claim onto an occupied cur/ name

    @Test func claimOntoExistingCurFileThrowsAndKeepsBoth() async throws {
        let fs = try makeFilesystemBackend(root: root)
        let job = namedJob(stream: "s", id: "c", payload: "p")
        let name = WireFormat.filename(for: job)
        try await fs.write(job)
        let written = try #require(bytes("new", name))
        try seed("cur", name, "occupant")

        let error = await thrownError { _ = try await fs.drainAvailable(limit: 10) }

        #expect(isEExistRenameFailure(error),
                "expected renameFailed(EEXIST), got \(String(describing: error))")
        #expect(text("cur", name) == "occupant")
        let claimed = filesIn(root, "claim")
        #expect(claimed.count == 1)
        #expect(claimed.first?.hasSuffix("-\(name)") == true)
        let claimedName = claimed.first
        #expect(claimedName.flatMap { bytes("claim", $0) } == written)
    }

    // MARK: - T6: complete onto an occupied done/ name

    @Test func completeOntoExistingDoneFileThrowsAndKeepsBoth() async throws {
        let fs = try makeFilesystemBackend(root: root)
        let job = namedJob(stream: "s", id: "d", payload: "p")
        let name = WireFormat.filename(for: job)
        try await fs.write(job)
        let written = try #require(bytes("new", name))
        _ = try await fs.drainAvailable(limit: 10)
        try #require(filesIn(root, "cur") == [name])
        try seed("done", name, "occupant")

        let error = await thrownError {
            try await fs.complete(JobID(rawValue: "d"), status: .done, artifacts: [])
        }

        #expect(isEExistRenameFailure(error),
                "expected renameFailed(EEXIST), got \(String(describing: error))")
        #expect(text("done", name) == "occupant")
        #expect(bytes("cur", name) == written)
        #expect(filesIn(root, "done").contains("\(job.id.rawValue).signal") == false)
    }

    // MARK: - T7: reclaim onto an occupied new/ name

    @Test func reclaimOntoExistingNewFileThrowsAndKeepsBoth() async throws {
        let fs = try makeFilesystemBackend(root: root)
        let job = namedJob(stream: "s", id: "r", payload: "p")
        let name = WireFormat.filename(for: job)
        try await fs.write(job)
        let written = try #require(bytes("new", name))
        _ = try await fs.drainAvailable(limit: 10)
        try #require(filesIn(root, "cur") == [name])
        try seed("new", name, "occupant")

        let error = await thrownError { _ = try await fs.reclaimInFlight() }

        #expect(isEExistRenameFailure(error),
                "expected renameFailed(EEXIST), got \(String(describing: error))")
        #expect(text("new", name) == "occupant")
        #expect(bytes("cur", name) == written)
    }

    // MARK: - T8: B-6 refusal move onto an occupied done/ name

    @Test func refusedFileOntoExistingDoneFileStaysWithoutThrowing() async throws {
        let fs = try makeFilesystemBackend(root: root)
        let name = WireFormat.filename(for: namedJob(stream: "s", id: "bad", payload: "p"))
        try seed("new", name, "not json")
        try seed("done", name, "occupant")

        var claimed = 0
        let error = await thrownError {
            claimed = try await fs.drainAvailable(limit: 10).count
        }

        #expect(error == nil, "expected no throw, got \(String(describing: error))")
        #expect(claimed == 0)
        #expect(text("done", name) == "occupant")
        #expect(text("cur", name) == "not json")
    }

    // MARK: - T9: stream-scoped B-6 refusal onto an occupied done/ name

    @Test func streamRefusedFileOntoExistingDoneFileStaysInNewWithoutThrowing() async throws {
        let fs = try makeFilesystemBackend(root: root)
        let name = WireFormat.filename(for: namedJob(stream: "s", id: "bad", payload: "p"))
        try seed("new", name, "not json")
        try seed("done", name, "occupant")

        var claimed = 0
        let error = await thrownError {
            claimed = try await fs.drainAvailable(stream: StreamID(rawValue: "s"), limit: 10).count
        }

        #expect(error == nil, "expected no throw, got \(String(describing: error))")
        #expect(claimed == 0)
        #expect(text("done", name) == "occupant")
        #expect(text("new", name) == "not json")
    }

    // MARK: - T10: batch completion withdraws its signal after a refused job move

    @Test func completeBatchOntoExistingDoneFileThrowsAndWithdrawsSignal() async throws {
        let fs = try makeFilesystemBackend(root: root)
        let job = namedJob(stream: "s", id: "d", payload: "p")
        let name = WireFormat.filename(for: job)
        try await fs.write(job)
        let written = try #require(bytes("new", name))
        _ = try await fs.drainAvailable(limit: 10)
        try #require(filesIn(root, "cur") == [name])
        try seed("done", name, "occupant")

        let error = await thrownError {
            _ = try await fs.completeBatch([(jobID: job.id, status: .done)])
        }

        #expect(isEExistRenameFailure(error),
                "expected renameFailed(EEXIST), got \(String(describing: error))")
        #expect(text("done", name) == "occupant")
        #expect(bytes("cur", name) == written)
        #expect(filesIn(root, "done").contains("\(job.id.rawValue).signal") == false)
    }

    // MARK: - helpers

    /// The bytes of one maildir entry, or nil when it does not exist.
    private func bytes(_ sub: String, _ name: String) -> Data? {
        FileManager.default.contents(
            atPath: root.appendingPathComponent(sub).appendingPathComponent(name).path)
    }

    /// The text of one maildir entry, or nil when it does not exist.
    private func text(_ sub: String, _ name: String) -> String? {
        bytes(sub, name).map { String(decoding: $0, as: UTF8.self) }
    }

    /// Plants `contents` as a maildir entry, as a foreign writer would.
    private func seed(_ sub: String, _ name: String, _ contents: String) throws {
        try Data(contents.utf8).write(
            to: root.appendingPathComponent(sub).appendingPathComponent(name))
    }

    /// The job a maildir entry holds, or nil when the entry is missing or does not decode.
    private func job(in sub: String, _ name: String) -> Job? {
        guard let data = bytes(sub, name) else { return nil }
        return try? WireFormat.decoder.decode(Job.self, from: data)
    }

    /// Runs `body` and returns the error it throws, or nil when it returns.
    /// Returning the error, rather than failing inside, lets each expectation
    /// after the call run and report on its own.
    private func thrownError<T>(_ body: () async throws -> T) async -> (any Error)? {
        do {
            _ = try await body()
            return nil
        } catch {
            return error
        }
    }

    /// True when `error` is `QueueError.renameFailed` whose underlying error is
    /// the POSIX EEXIST from the NSPOSIXErrorDomain, the code a no-replace publish returns.
    private func isEExistRenameFailure(_ error: (any Error)?) -> Bool {
        guard let queueError = error as? QueueError,
              case .renameFailed(from: _, to: _, underlying: let underlying) = queueError
        else { return false }
        let posix = underlying as NSError
        return posix.domain == NSPOSIXErrorDomain
            && posix.code == Int(POSIXErrorCode.EEXIST.rawValue)
    }
}
