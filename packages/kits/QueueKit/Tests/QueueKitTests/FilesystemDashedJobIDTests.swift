// FilesystemDashedJobIDTests.swift
//
// Covers the FilesystemBackend's job-id matching on both completion paths,
// `complete` and `completeBatch` (ruling S-13).
//
// A cur/ file is named `{hlc}-{stream}-{jobid}`. A job id may contain "-", and
// a stream id may too, so the text after the last "-" of a file name is not
// always the job id: "x/a-b" and "x-a/b" both end in "-a-b". Completion must
// match on the id stored in the file, never on a name suffix alone.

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

@Suite("FilesystemDashedJobIDTests (ruling S-13)")
final class FilesystemDashedJobIDTests {

    let root: URL

    init() throws {
        root = try makeQueueRoot()
    }

    deinit {
        try? FileManager.default.removeItem(at: root)
    }

    // MARK: - T1: dashed id through completeBatch

    @Test func completeBatchCompletesJobWithDashedID() async throws {
        let fs = try makeFilesystemBackend(root: root)
        let job = namedJob(stream: "s", id: "a-b", physical: 1)
        try await fs.write(job)
        _ = try await fs.drainAvailable(limit: 100_000)
        try #require(filesIn(root, "cur") == [fileName(job)])

        let completed = try await fs.completeBatch(
            [(jobID: JobID(rawValue: "a-b"), status: .done)])

        #expect(completed == 1)
        #expect(filesIn(root, "cur").isEmpty)
        #expect(filesIn(root, "done").contains(fileName(job)))
        #expect(filesIn(root, "done").contains("a-b.signal"))
    }

    // MARK: - T6: batch counts a duplicate id once

    @Test func completeBatchCountsDuplicateIDOnce() async throws {
        let fs = try makeFilesystemBackend(root: root)
        let job = namedJob(stream: "x", id: "a-b", physical: 1)
        try await fs.write(job)
        _ = try await fs.drainAvailable(limit: 1)
        try #require(filesIn(root, "cur") == [fileName(job)])

        let completed = try await fs.completeBatch(
            [(jobID: job.id, status: .done),
             (jobID: job.id, status: .done)])

        #expect(completed == 1)
        #expect(filesIn(root, "cur").isEmpty)
        #expect(filesIn(root, "done") == [fileName(job), "a-b.signal"].sorted())
    }

    // MARK: - T2: batch collision across streams

    @Test func completeBatchSkipsSameSuffixOfAnotherStream() async throws {
        let fs = try makeFilesystemBackend(root: root)
        let xJob = namedJob(stream: "x", id: "a-b", physical: 1)
        let xaJob = namedJob(stream: "x-a", id: "b", physical: 2)
        try await fs.write(xJob)
        try await fs.write(xaJob)
        _ = try await fs.drainAvailable(limit: 100_000)
        try #require(filesIn(root, "cur").count == 2)

        let first = try await fs.completeBatch(
            [(jobID: JobID(rawValue: "b"), status: .done)])

        #expect(first == 1)
        #expect(filesIn(root, "cur") == [fileName(xJob)])
        #expect(filesIn(root, "done").contains(fileName(xaJob)))
        let remaining = try await inFlightKeys(fs)
        #expect(remaining == ["x/a-b"])

        let second = try await fs.completeBatch(
            [(jobID: JobID(rawValue: "a-b"), status: .done)])

        #expect(second == 1)
        #expect(filesIn(root, "cur").isEmpty)
        #expect(filesIn(root, "done").contains(fileName(xJob)))
    }

    // MARK: - T3: batch suffix that is not the stored id

    @Test func completeBatchIgnoresSuffixThatIsNotTheStoredID() async throws {
        let fs = try makeFilesystemBackend(root: root)
        let job = namedJob(stream: "x", id: "a-b", physical: 1)
        try await fs.write(job)
        _ = try await fs.drainAvailable(limit: 100_000)
        try #require(filesIn(root, "cur") == [fileName(job)])

        let completed = try await fs.completeBatch(
            [(jobID: JobID(rawValue: "b"), status: .done)])

        #expect(completed == 0)
        #expect(filesIn(root, "cur") == [fileName(job)])
        #expect(filesIn(root, "done").isEmpty)
        #expect(filesIn(root, "done").contains("b.signal") == false)
    }

    // MARK: - T4: single complete with suffix-only candidate

    @Test func completeThrowsJobNotFoundForSuffixOnly() async throws {
        let fs = try makeFilesystemBackend(root: root)
        let job = namedJob(stream: "x", id: "a-b", physical: 1)
        try await fs.write(job)
        _ = try await fs.drainAvailable(limit: 100_000)
        try #require(filesIn(root, "cur") == [fileName(job)])

        do {
            try await fs.complete(
                JobID(rawValue: "b"), status: .done, artifacts: [])
            Issue.record("complete(\"b\") returned; expected QueueError.jobNotFound")
        } catch QueueError.jobNotFound(let id) {
            #expect(id.rawValue == "b")
        } catch {
            Issue.record("complete(\"b\") threw \(error); expected QueueError.jobNotFound")
        }

        #expect(filesIn(root, "cur") == [fileName(job)])
        #expect(filesIn(root, "done").contains("b.signal") == false)
        #expect(filesIn(root, "done").isEmpty)
    }

    // MARK: - T5: single complete with colliding suffixes

    @Test func completeRoutesCollidingSuffixByStoredID() async throws {
        let fs = try makeFilesystemBackend(root: root)
        let xJob = namedJob(stream: "x", id: "a-b", physical: 1)
        let xaJob = namedJob(stream: "x-a", id: "b", physical: 2)
        try await fs.write(xJob)
        try await fs.write(xaJob)
        _ = try await fs.drainAvailable(limit: 100_000)
        try #require(filesIn(root, "cur").count == 2)

        try await fs.complete(
            JobID(rawValue: "b"), status: .done, artifacts: [])

        #expect(filesIn(root, "cur") == [fileName(xJob)])
        #expect(filesIn(root, "done").contains(fileName(xaJob)))
        #expect(filesIn(root, "done").contains(fileName(xJob)) == false)

        try await fs.complete(
            JobID(rawValue: "a-b"), status: .done, artifacts: [])

        #expect(filesIn(root, "cur").isEmpty)
        #expect(filesIn(root, "done").contains(fileName(xJob)))
    }

    // MARK: - helpers

    /// The file name a job is stored under in cur/ and done/.
    private func fileName(_ job: Job) -> String {
        WireFormat.filename(for: job)
    }

    /// "stream/id" for every job the backend reports in flight.
    private func inFlightKeys(_ fs: FilesystemBackend) async throws -> [String] {
        try await fs.inFlight().map { "\($0.streamID.rawValue)/\($0.id.rawValue)" }
    }
}
