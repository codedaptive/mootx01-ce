// BulkIngestTests+SameBatchRevision.swift
//
// BulkIngestTests: two revisions of one logical position in one batch leave one live slot, with and
// without a sidecar. The suite: BulkIngestTests.swift; its helpers: BulkIngestTests+Fixtures.swift and
// BulkIngestTests+RevisionExpectations.swift.

import Testing
import EngramLib
import PersistenceKit
import PersistenceKitSQLite
import Foundation
@testable import SynapseKit

extension BulkIngestTests {
    // ── Same-batch revisions of one logical position ─────────
    //
    // One addPayloads call may carry two records at one logical position
    // (itemID, vectorIndex, modelID). The batch must leave what sequential adds
    // leave: the final revision holds the position's one live slot in the
    // resident array, the sidecar and the search. modelVersion is not part of
    // the position, so two versions of one position are one slot. The whole
    // original batch is finite-validated before any write.

    /// Path: immediate sidecar write. A filler batch runs first so the batch
    /// under test is measured alone: the batch is one bulk maintenance pass and
    /// costs one sidecar write.
    @Test func sameBatchRevisionLeavesOneLiveSlotWithSidecar() async throws {
        let storage = try makeScratchStorage()
        try await storage.open(schema: VectorStore.schemaDeclaration)
        let sideURL = sidecarURL()
        let store = VectorStore(storage: storage, sidecarURL: sideURL)
        let now = Date(timeIntervalSince1970: 1_700_000_000)

        try await store.addPayloads(revisionFillers(count: 1, now: now))
        let writesBefore = await store.sidecarWriteCount
        try await store.addPayloads([
            versionedRevision(modelVersion: "1", blocks: 0, now: now),
            versionedRevision(modelVersion: "2", blocks: 7, now: now),
        ])
        let writesAfter = await store.sidecarWriteCount
        let batchWrites = writesAfter - writesBefore
        #expect(batchWrites == 1,
                "one batch is one bulk maintenance pass: one sidecar write; got \(batchWrites)")
        try await expectOneLiveRevisionSlot(store)

        // The sidecar on disk holds the filler's one live slot and the batch's
        // one live slot for the position: two live slots in all.
        let onDisk = ResidentArrayStore(sidecarURL: sideURL)
        try await onDisk.load()
        #expect(await onDisk.snapshot().liveCount == 2,
                "the sidecar file holds the filler and one live slot for the position: 2")
    }

    /// Path: memory-only immediate write. The batch is deduplicated by logical
    /// position before its final record is merged into the resident snapshot.
    @Test func sameBatchRevisionLeavesOneLiveSlotMemoryOnly() async throws {
        let storage = try makeScratchStorage()
        try await storage.open(schema: VectorStore.schemaDeclaration)
        let store = VectorStore(storage: storage, sidecarURL: nil)
        let now = Date(timeIntervalSince1970: 1_700_000_000)

        try await store.addPayloads([
            versionedRevision(modelVersion: "1", blocks: 0, now: now),
            versionedRevision(modelVersion: "2", blocks: 7, now: now),
        ])
        try await expectOneLiveRevisionSlot(store)
    }

    /// Path: immediate memory-only write. One batch holds two `modelVersion "1"`
    /// records of one logical position. The later payload is the one that
    /// remains, and the batch leaves one live slot at modelVersion "1" (SPEC B-3e).
    @Test func sameBatchSameVersionMemoryOnlyKeepsLastPayload() async throws {
        let storage = try makeScratchStorage()
        try await storage.open(schema: VectorStore.schemaDeclaration)
        let store = VectorStore(storage: storage, sidecarURL: nil)
        let now = Date(timeIntervalSince1970: 1_700_000_000)

        try await store.addPayloads([
            versionedRevision(modelVersion: "1", blocks: 0, now: now),
            versionedRevision(modelVersion: "1", blocks: 7, now: now),
        ])
        try await expectOneLiveSameVersionPayload(store)
    }

    /// Path: immediate sidecar write. One batch holds two `modelVersion "1"`
    /// records of one logical position. The later payload wins in the resident
    /// array, and the sidecar on disk holds one live slot for the position.
    @Test func sameBatchSameVersionSidecarKeepsLastPayload() async throws {
        let storage = try makeScratchStorage()
        try await storage.open(schema: VectorStore.schemaDeclaration)
        let sideURL = sidecarURL()
        let store = VectorStore(storage: storage, sidecarURL: sideURL)
        let now = Date(timeIntervalSince1970: 1_700_000_000)

        try await store.addPayloads([
            versionedRevision(modelVersion: "1", blocks: 0, now: now),
            versionedRevision(modelVersion: "1", blocks: 7, now: now),
        ])
        try await expectOneLiveSameVersionPayload(store)

        let onDisk = ResidentArrayStore(sidecarURL: sideURL)
        try await onDisk.load()
        #expect(await onDisk.snapshot().liveCount == 1,
                "the sidecar file holds one live slot for the position")
    }
}
