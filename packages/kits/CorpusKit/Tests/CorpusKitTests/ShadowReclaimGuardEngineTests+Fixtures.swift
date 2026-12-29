// ShadowReclaimGuardEngineTests fixtures shared by the split files of the suite declared in ShadowReclaimGuardEngineTests.swift.

import Foundation
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitTestSupport
import SynapseKit
import CorpusKitProviders
import Testing
@testable import CorpusKit
import CorpusKitTestSupport

extension ShadowReclaimGuardEngineTests {
    /// Process 1: runs a reindex that publishes the RI model's first generation (S = 1),
    /// then leaves an orphan for `orphanModelID` with a ghost row. Returns S and G.
    func stageEngineEstate(
        _ estate: ShadowGuardEstate, source: any CorpusContentSource, orphanModelID: String
    ) async throws -> (serving: Int64, orphan: Int64) {
        let storage = try await runBlockingTestWork { try estate.open() }
        let engine = try await shadowGuardRIEngine(storage, source: source)
        try await engine.reindex(now: Self.engineNow)
        let serving = try await shadowGuardServing(storage, modelID: Self.riModelID)
        let orphan = try await shadowGuardLeaveOrphan(
            try VectorStore.shared(
                for: storage, sidecarURL: VectorStore.defaultSidecarURL(for: storage)),
            modelID: orphanModelID,
            ghostItemID: "ghost",
            now: Self.engineNow)
        await storage.close()
        return (serving, orphan)
    }

    /// The three canonical documents the shared engine fixture indexes.
    func makeSource() async -> ShadowGuardContentSource {
        let source = ShadowGuardContentSource()
        await source.put(id: "doc-1", text: "brown fox")
        await source.put(id: "doc-2", text: "machine learning")
        await source.put(id: "doc-3", text: "household pets")
        return source
    }

    /// The model the trainable random-indexing slot writes under.
    static let riModelID = "random-indexing-v1"

    /// Fixed clock for every engine call. The engines take `now` as a parameter, so the
    /// tests never read the wall clock.
    static let engineNow = Date(timeIntervalSinceReferenceDate: 25_000_000)

    /// The same three documents behind the fault seam ReindexAbortPathTests uses, unarmed.
    func makeFaultingSource() async -> FaultingContentSource {
        let source = FaultingContentSource()
        await source.put(id: "doc-1", text: "brown fox")
        await source.put(id: "doc-2", text: "machine learning")
        await source.put(id: "doc-3", text: "household pets")
        return source
    }

    /// A source for T5. It wraps the shared fixture source and, on its first `record(for:)`
    /// call during training, does two things. It arms `cell`, so every later query of
    /// `vector_generations` throws. It also cancels the task that runs the training. The
    /// budget then reports `.cancelled`, and the reindex takes its skip path. That path's
    /// abandon is the first `vector_generations` query after the arm, so it is the call that fails.
    actor SkipPathFaultSource: CorpusContentSource {
        private let inner: ShadowGuardContentSource
        private let cell: FaultCell
        private var fired = false

        init(inner: ShadowGuardContentSource, cell: FaultCell) {
            self.inner = inner
            self.cell = cell
        }

        func record(for id: CorpusContentID) async throws -> CorpusContentRecord? {
            if !fired {
                fired = true
                cell.arm(.backendUnavailable(reason: "INJECTED_SKIP_ABANDON_FAULT"))
                // The training budget reads the cancellation of the task that runs it. The
                // training runs in a child task, so the current task here is that child.
                withUnsafeCurrentTask { $0?.cancel() }
            }
            return try await inner.record(for: id)
        }

        func activeContentIDs() async throws -> [CorpusContentID] {
            try await inner.activeContentIDs()
        }

        func activeContentIDs(limit: Int) async throws -> [CorpusContentID] {
            try await inner.activeContentIDs(limit: limit)
        }

        func changes(since cursor: String?, limit: Int) async throws -> CorpusContentChangeBatch {
            try await inner.changes(since: cursor, limit: limit)
        }
    }

    /// A model that no slot owns. Its orphan checks that the engine leaves other models alone.
    static let foreignModelID = "foreign-model-v1"

    /// Three documents, the corpus size the existing shadow tests use.
    static let engineDocumentIDs = ["doc-1", "doc-2", "doc-3"]

    struct ListingFailure: Error {}

    actor ListingFaultSource: CorpusContentSource {
        private let inner: ShadowGuardContentSource
        private var armed = false

        init(_ inner: ShadowGuardContentSource) { self.inner = inner }
        func arm() { armed = true }
        func record(for id: CorpusContentID) async throws -> CorpusContentRecord? {
            try await inner.record(for: id)
        }
        func activeContentIDs() async throws -> [CorpusContentID] {
            if armed { armed = false; throw ListingFailure() }
            return try await inner.activeContentIDs()
        }
        func activeContentIDs(limit: Int) async throws -> [CorpusContentID] {
            Array(try await activeContentIDs().prefix(limit))
        }
        func changes(since cursor: String?, limit: Int) async throws -> CorpusContentChangeBatch {
            try await inner.changes(since: cursor, limit: limit)
        }
    }
}
