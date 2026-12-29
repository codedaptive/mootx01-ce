// BulkIngestTests+SameBatchAcrossPaths.swift
//
// BulkIngestTests: same-batch records at distinct positions both survive, and same-batch revisions
// across calls and deferred windows publish one slot. The suite: BulkIngestTests.swift; its helpers:
// BulkIngestTests+Fixtures.swift and BulkIngestTests+RevisionExpectations.swift.

import Testing
import EngramLib
import PersistenceKit
import PersistenceKitSQLite
import Foundation
@testable import SynapseKit

extension BulkIngestTests {
    /// CONTROL. Records under one itemID that differ in vectorIndex or modelID
    /// are distinct logical positions, so the batch keeps every one of them, each
    /// with its own payload. The batch holds (versioned, 0, test-model, E0),
    /// (versioned, 1, test-model, E7) and (versioned, 0, other-model, E7). The
    /// dedup keys on the full logical position, so it leaves all three in place.
    /// Checked memory-only and sidecar-backed.
    /// Scoped mutant proof: making only dedupLastWins' two keys itemID-only
    /// failed the resident-slot assertions in both modes (one slot, expected three).
    @Test func sameBatchDistinctIndexAndModelBothSurvive() async throws {
        let now = Date(timeIntervalSince1970: 1_700_000_000)
        let batch = [
            VectorPayloadInput(itemID: "versioned", vectorIndex: 0,
                               payload: VectorPayload(engram: Engram(blocks: 0, 0, 0, 0)),
                               modelID: "test-model", modelVersion: "1", filedAt: now),
            VectorPayloadInput(itemID: "versioned", vectorIndex: 1,
                               payload: VectorPayload(engram: Engram(blocks: 7, 0, 0, 0)),
                               modelID: "test-model", modelVersion: "1", filedAt: now),
            VectorPayloadInput(itemID: "versioned", vectorIndex: 0,
                               payload: VectorPayload(engram: Engram(blocks: 7, 0, 0, 0)),
                               modelID: "other-model", modelVersion: "1", filedAt: now),
        ]

        for sideURL in [nil, sidecarURL()] as [URL?] {
            let storage = try makeScratchStorage()
            try await storage.open(schema: VectorStore.schemaDeclaration)
            let store = VectorStore(storage: storage, sidecarURL: sideURL)
            // Build the empty resident index before the writes; a first build
            // after upsert would reload the table and hide batch dedup defects.
            let empty = try await store.findNearest(
                probe: Engram(blocks: 7, 0, 0, 0), modelID: "test-model", limit: 1)
            #expect(empty.isEmpty)
            #expect(await store.snapshotForTesting().count == 0)
            try await store.addPayloads(batch)

            let snap = await store.snapshotForTesting()
            let live = (0..<Int(snap.count)).filter { !snap.isTombstoned($0) }.map { snap.keys[$0] }
            let slots = live.map { "\($0.vectorIndex)/\($0.modelID)" }.sorted()
            #expect(slots == ["0/other-model", "0/test-model", "1/test-model"],
                    "live slots for versioned: \(slots)")

            let testHits = try await store.findNearest(
                probe: Engram(blocks: 7, 0, 0, 0), modelID: "test-model", limit: 5)
            #expect(testHits.map(\.itemID) == ["versioned", "versioned"])
            #expect(testHits.map(\.distance) == [0, 3])

            let other = try await store.findNearest(
                probe: Engram(blocks: 7, 0, 0, 0), modelID: "other-model", limit: 5)
            #expect(other.map(\.itemID) == ["versioned"])
            #expect(other.first?.distance == 0)

            if let sideURL {
                let onDisk = ResidentArrayStore(sidecarURL: sideURL)
                try await onDisk.load()
                #expect(await onDisk.snapshot().liveCount == 3,
                        "the sidecar file holds one live slot per distinct position: 3")
            }
        }
    }

    /// Two calls at one position with a sidecar. The second call replaces the
    /// first in the resident array, and the file on disk holds one live slot.
    @Test func sidecarRevisionAcrossCallsKeepsOnlyTheFinal() async throws {
        let storage = try makeScratchStorage()
        try await storage.open(schema: VectorStore.schemaDeclaration)
        let sideURL = sidecarURL()
        let store = VectorStore(storage: storage, sidecarURL: sideURL)
        let now = Date(timeIntervalSince1970: 1_700_000_000)

        try await store.addPayloads([versionedRevision(modelVersion: "1", blocks: 0, now: now)])
        try await store.addPayloads([versionedRevision(modelVersion: "2", blocks: 7, now: now)])
        try await expectOneLiveRevisionSlot(store)

        let onDisk = ResidentArrayStore(sidecarURL: sideURL)
        try await onDisk.load()
        #expect(await onDisk.snapshot().liveCount == 1,
                "the sidecar file holds one live slot for the position")
    }

    /// Path: deferred window with a sidecar. Only the final record at the batch's
    /// logical position enters the deferred sidecar append; the window's one
    /// write at publish leaves one live slot for that position.
    @Test func deferredSidecarSameBatchRevisionPublishesOneSlot() async throws {
        let storage = try makeScratchStorage()
        try await storage.open(schema: VectorStore.schemaDeclaration)
        let sideURL = sidecarURL()
        let store = VectorStore(storage: storage, sidecarURL: sideURL)
        let now = Date(timeIntervalSince1970: 1_700_000_000)

        try await store.beginDeferredIndex()
        try await store.addPayloads([
            versionedRevision(modelVersion: "1", blocks: 0, now: now),
            versionedRevision(modelVersion: "2", blocks: 7, now: now),
        ])
        try await store.publishResidentIndex()
        try await expectOneLiveRevisionSlot(store)

        let onDisk = ResidentArrayStore(sidecarURL: sideURL)
        try await onDisk.load()
        #expect(await onDisk.snapshot().liveCount == 1,
                "the sidecar written at publish holds one live slot for the position")
    }

    /// CONTROL. Path: memory-only deferred window with the same one-batch
    /// v1-then-v2 write, then publish. The publish keeps the last revision of each
    /// logical position before it touches the indexes. This control is green on
    /// the 5.0.1 code, where that publish dedup is the only dedup on this path. It
    /// discriminates against a mutant that removes both the early batch dedup and
    /// the publish dedup.
    @Test func deferredMemoryOnlySameBatchRevisionPublishesOneSlot() async throws {
        let storage = try makeScratchStorage()
        try await storage.open(schema: VectorStore.schemaDeclaration)
        let store = VectorStore(storage: storage, sidecarURL: nil)
        let now = Date(timeIntervalSince1970: 1_700_000_000)

        try await store.beginDeferredIndex()
        try await store.addPayloads([
            versionedRevision(modelVersion: "1", blocks: 0, now: now),
            versionedRevision(modelVersion: "2", blocks: 7, now: now),
        ])
        try await store.publishResidentIndex()
        try await expectOneLiveRevisionSlot(store)
    }
}
