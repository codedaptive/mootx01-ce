// BulkIngestTests+MemoryOnlyRevision.swift
//
// BulkIngestTests: a memory-only revision of one logical position leaves one live slot on each write
// path. The suite: BulkIngestTests.swift; its helpers: BulkIngestTests+Fixtures.swift and
// BulkIngestTests+RevisionExpectations.swift.

import Testing
import EngramLib
import PersistenceKit
import PersistenceKitSQLite
import Foundation
@testable import SynapseKit

extension BulkIngestTests {
    // ── Memory-only revision of one logical position ──────────
    //
    // Each test makes v1 resident first (an immediate write, outside any
    // deferred window), then writes v2 of the same logical position
    // (itemID, vectorIndex, modelID) through one write path. The logical
    // position excludes modelVersion, so v2 replaces v1: exactly one live slot
    // must remain, holding v2 (SPEC B-3b, B-3e). The four tests cover the four
    // write paths that can land v2 on a resident snapshot that already holds v1.

    /// Path: the immediate memory-only write. `addPayloads` merges the batch into
    /// the resident snapshot with `mergeBatchIntoSnapshot`. No deferred window is
    /// open, so v2 replaces v1 in the write that lands it.
    @Test func memoryOnlyImmediateRevisionLeavesOneLiveSlot() async throws {
        let storage = try makeScratchStorage()
        try await storage.open(schema: VectorStore.schemaDeclaration)
        let store = VectorStore(storage: storage, sidecarURL: nil)
        let now = Date(timeIntervalSince1970: 1_700_000_000)

        try await store.addPayloads([versionedRevision(modelVersion: "1", blocks: 0, now: now)])
        try await store.addPayloads([versionedRevision(modelVersion: "2", blocks: 7, now: now)])

        try await expectOneLiveRevisionSlot(store)
    }

    /// Path: deferred window with a one-record delta, so `publishResidentIndex`
    /// takes its incremental branch. That branch removes the replaced v1 key from
    /// the indexes and adds v2. It does not call `mergeBatchIntoSnapshot`.
    @Test func memoryOnlyDeferredIncrementalPublishRevisionLeavesOneLiveSlot() async throws {
        let storage = try makeScratchStorage()
        try await storage.open(schema: VectorStore.schemaDeclaration)
        let store = VectorStore(storage: storage, sidecarURL: nil)
        let now = Date(timeIntervalSince1970: 1_700_000_000)

        try await store.addPayloads([versionedRevision(modelVersion: "1", blocks: 0, now: now)])
        try await store.beginDeferredIndex()
        try await store.addPayloads([versionedRevision(modelVersion: "2", blocks: 7, now: now)])
        try await store.publishResidentIndex()

        try await expectOneLiveRevisionSlot(store)
    }

    /// Path: deferred window with a 257-record delta, so `publishResidentIndex`
    /// takes its full branch. The delta is 257 because v2 and 256 fillers have
    /// distinct logical positions, and 257 exceeds `incrementalPublishLimit`
    /// (256). The full branch merges the delta into the published snapshot with
    /// `mergeBatchIntoSnapshot`.
    @Test func memoryOnlyDeferredFullPublishRevisionLeavesOneLiveSlot() async throws {
        let storage = try makeScratchStorage()
        try await storage.open(schema: VectorStore.schemaDeclaration)
        let store = VectorStore(storage: storage, sidecarURL: nil)
        let now = Date(timeIntervalSince1970: 1_700_000_000)

        try await store.addPayloads([versionedRevision(modelVersion: "1", blocks: 0, now: now)])
        try await store.beginDeferredIndex()
        try await store.addPayloads(
            [versionedRevision(modelVersion: "2", blocks: 7, now: now)]
                + revisionFillers(count: 256, now: now))
        try await store.publishResidentIndex()

        try await expectOneLiveRevisionSlot(store)
    }

    /// Path: the back-pressure flush inside a deferred window. With
    /// `deferredPendingLimit: 0`, the first deferred record is over the limit, so
    /// `_flushDeferredPending()` runs inside the `addPayloads` call. It merges v2
    /// onto the snapshot that holds v1 with `mergeBatchIntoSnapshot`. The window
    /// stays open until `publishResidentIndex`, which then finds nothing pending.
    @Test func memoryOnlyBackPressureFlushRevisionLeavesOneLiveSlot() async throws {
        let storage = try makeScratchStorage()
        try await storage.open(schema: VectorStore.schemaDeclaration)
        let store = VectorStore(storage: storage, sidecarURL: nil, deferredPendingLimit: 0)
        let now = Date(timeIntervalSince1970: 1_700_000_000)

        try await store.addPayloads([versionedRevision(modelVersion: "1", blocks: 0, now: now)])
        try await store.beginDeferredIndex()
        try await store.addPayloads([versionedRevision(modelVersion: "2", blocks: 7, now: now)])
        try await expectFlushedRevisionBeforePublish(store)
        try await store.publishResidentIndex()

        try await expectOneLiveRevisionSlot(store)
    }
}
