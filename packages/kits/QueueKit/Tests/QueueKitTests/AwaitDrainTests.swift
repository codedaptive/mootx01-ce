// AwaitDrainTests.swift
//
// Covers the await-empty latch: `QueueKit.awaitDrain(...)` blocks until both
// maildir frontiers
// (pending `new/` plus `claim/` mid-claim, and in-flight `cur/`) are clear, returns promptly on an
// already-empty queue, and times out rather than hanging when work never
// completes.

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

@Suite("awaitDrain await-empty latch (QUEUEKIT_SPEC B-5, I-2)")
final class AwaitDrainTests {

    let root: URL

    init() throws {
        root = try makeQueueRoot()
    }

    deinit {
        try? FileManager.default.removeItem(at: root)
    }

    // MARK: - Returns promptly on an already-empty queue

    @Test func awaitDrainReturnsPromptlyWhenAlreadyEmpty() async throws {
        let kit = try makeFilesystemKit(root: root)
        let start = ContinuousClock.now
        try await kit.awaitDrain()
        let elapsed = ContinuousClock.now - start
        #expect(elapsed < .milliseconds(15))
    }

    // MARK: - Releases only after the last job is drained AND replied

    @Test func awaitDrainReleasesAfterFullProcessing() async throws {
        let kit = try makeFilesystemKit(root: root)
        try await kit.send(taggedJob("a"))
        try await kit.send(taggedJob("b"))

        let worker = Task {
            try await Task.sleep(for: .milliseconds(30))
            let batch = try await kit.drain(limit: 100_000)
            for pair in batch {
                try await kit.reply(
                    to: pair.job.id, status: .done, artifacts: [])
            }
        }

        try await kit.awaitDrain()
        try await worker.value

        #expect(try await kit.inFlight().isEmpty)
        let pending = try await kit.backend.pendingCount()
        #expect(pending == 0)
        #expect(try await kit.completed().count == 2)
    }

    // MARK: - Does NOT release while a job is claimed but not replied

    @Test func awaitDrainBlocksWhileInFlight() async throws {
        let kit = try makeFilesystemKit(root: root)
        try await kit.send(taggedJob("a"))
        _ = try await kit.drain(limit: 100_000)
        #expect(try await kit.inFlight().count == 1)

        await #expect(throws: QueueError.self) {
            try await kit.awaitDrain(
                pollInterval: .milliseconds(10), timeout: .milliseconds(120))
        }
    }

    // MARK: - Stream-scoped barrier ignores other streams

    @Test func awaitDrainStreamIgnoresOtherStreams() async throws {
        let kit = try makeFilesystemKit(root: root)
        try await kit.send(taggedJob("e", stream: "encode"))
        try await kit.send(taggedJob("d1", stream: "dreaming"))
        try await kit.send(taggedJob("d2", stream: "dreaming"))

        let batch = try await kit.drain(stream: StreamID(rawValue: "encode"), limit: 100_000)
        #expect(batch.count == 1)
        for pair in batch {
            try await kit.reply(to: pair.job.id, status: .done, artifacts: [])
        }

        let start = ContinuousClock.now
        try await kit.awaitDrain(
            stream: StreamID(rawValue: "encode"),
            pollInterval: .milliseconds(20), timeout: .seconds(5))
        #expect((ContinuousClock.now - start) < .seconds(1))

        await #expect(throws: QueueError.self) {
            try await kit.awaitDrain(
                pollInterval: .milliseconds(10), timeout: .milliseconds(120))
        }
    }

    // MARK: - Times out rather than hanging when pending never clears

    @Test func awaitDrainTimesOutOnStuckPending() async throws {
        let kit = try makeFilesystemKit(root: root)
        try await kit.send(taggedJob("a"))
        var threwTimeout = false
        do {
            try await kit.awaitDrain(
                pollInterval: .milliseconds(10), timeout: .milliseconds(100))
        } catch QueueError.drainTimeout(let pending, let inFlight) {
            threwTimeout = true
            #expect(pending == 1)
            #expect(inFlight == 0)
        }
        #expect(threwTimeout)
    }

    @Test func awaitDrainTimesOutWhenProgressStalls() async throws {
        let kit = try makeFilesystemKit(root: root)
        for tag in ["a", "b", "c"] { try await kit.send(taggedJob(tag)) }
        let batch = try await kit.drain(limit: 100_000)
        try await kit.reply(to: batch[0].job.id, status: .done, artifacts: [])

        var threwTimeout = false
        do {
            try await kit.awaitDrain(
                pollInterval: .milliseconds(10), timeout: .milliseconds(150))
        } catch QueueError.drainTimeout(let pending, let inFlight) {
            threwTimeout = true
            #expect(pending == 0)
            #expect(inFlight == 2)
        }
        #expect(threwTimeout)
    }

    // MARK: - A job between the two claim renames is still outstanding

    /// Move the one file in `new/` into `claim/` under a claim-attempt name,
    /// the state `claimEntry` leaves a job in between its two renames.
    private func holdInClaim() throws {
        let fm = FileManager.default
        let newDir = root.appendingPathComponent("new")
        let entry = try #require(try fm.contentsOfDirectory(atPath: newDir.path).first)
        let claimDir = root.appendingPathComponent("claim")
        try fm.createDirectory(at: claimDir, withIntermediateDirectories: true)
        try fm.moveItem(at: newDir.appendingPathComponent(entry),
                        to: claimDir.appendingPathComponent(String(repeating: "0", count: 32) + "-" + entry))
    }

    @Test func awaitDrainCountsAJobHeldInClaim() async throws {
        let kit = try makeFilesystemKit(root: root)
        try await kit.send(taggedJob("a"))
        try holdInClaim()
        #expect(try await kit.pendingCount() == 1, "a job in claim/ is pending")
        #expect(try await kit.pendingCount(stream: StreamID(rawValue: "encode")) == 1)
        #expect(try await kit.pendingCount(stream: StreamID(rawValue: "other")) == 0)
        var threwTimeout = false
        do {
            try await kit.awaitDrain(
                pollInterval: .milliseconds(5), timeout: .milliseconds(50))
        } catch QueueError.drainTimeout(let pending, let inFlight) {
            threwTimeout = true
            #expect(pending == 1)
            #expect(inFlight == 0)
        }
        #expect(threwTimeout, "a job held in claim/ must keep the wait open")
    }

    @Test func pendingCountFailsOnAnUnreadableClaimDirectory() async throws {
        let kit = try makeFilesystemKit(root: root)
        let claimDir = root.appendingPathComponent("claim")
        let fm = FileManager.default
        try fm.createDirectory(at: claimDir, withIntermediateDirectories: true)
        try fm.setAttributes([.posixPermissions: 0o000], ofItemAtPath: claimDir.path)
        defer { try? fm.setAttributes([.posixPermissions: 0o755], ofItemAtPath: claimDir.path) }
        await #expect { _ = try await kit.pendingCount() } throws: { Self.isBackendUnavailable($0) }
        await #expect {
            _ = try await kit.pendingCount(stream: StreamID(rawValue: "encode"))
        } throws: { Self.isBackendUnavailable($0) }
    }

    private static func isBackendUnavailable(_ error: any Error) -> Bool {
        if case QueueError.backendUnavailable = error { return true }
        return false
    }

    @Test func pendingCountReadsAMissingClaimDirectoryAsZero() async throws {
        let kit = try makeFilesystemKit(root: root)
        try await kit.send(taggedJob("a"))
        try FileManager.default.removeItem(at: root.appendingPathComponent("claim"))
        #expect(try await kit.pendingCount() == 1)
        #expect(try await kit.pendingCount(stream: StreamID(rawValue: "encode")) == 1)
    }
}
