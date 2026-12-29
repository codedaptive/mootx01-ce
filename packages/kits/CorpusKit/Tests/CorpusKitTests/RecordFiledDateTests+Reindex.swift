// RecordFiledDateTests: reindex tests. The suite and its traits are declared in RecordFiledDateTests.swift.

import CorpusKitProviders
import CorpusKitTestSupport
import Foundation
import PersistenceKit
import PersistenceKitSQLite
import QueueKit
import SQLite3
import SubstrateTypes
import SynapseKit
import Testing
@testable import CorpusKit

extension RecordFiledDateTests {
    /// G1. A standalone reindex re-embeds a record. Each vector row it writes
    /// is filed at the document's capture date, not at the reindex instant.
    @Test("G1: standalone reindex files every vector at the document's capture date")
    func g1StandaloneReindexKeepsCaptureDate() async throws {
        let storage = try await runBlockingTestWork { try makeScratchStorage() }
        // One document: each ingest into a young trainable basis retrains it
        // and re-embeds the corpus, so a longer ingest sequence only adds cost.
        let engine = try await CorpusContentEngine(
            standaloneOn: storage,
            models: [.default, .randomIndexing(provider: RandomIndexingProvider())])
        try await engine.ingest("harbour ferry tide crossing note alpha beta",
                                contentID: "a", now: FiledInstant.file)
        // Precondition: the ingest itself files at the capture date.
        let beforeRows = try await Self.filedVectorRows(storage, itemID: "a")
        try #require(!beforeRows.isEmpty, "ingest wrote no vector rows for a")
        #expect(Self.misfiled(beforeRows, expected: FiledInstant.fileMillis).isEmpty,
                "after ingest: \(Self.misfiled(beforeRows, expected: FiledInstant.fileMillis))")

        try await engine.reindex(now: FiledInstant.write)

        let afterRows = try await Self.filedVectorRows(storage, itemID: "a")
        try #require(!afterRows.isEmpty, "reindex left no vector rows for a")
        let wrong = Self.misfiled(afterRows, expected: FiledInstant.fileMillis)
        #expect(wrong.isEmpty,
                "\(wrong.count) of \(afterRows.count) rows for a are not filed at the capture date \(FiledInstant.fileMillis): \(wrong)")
    }

    /// G2. An item whose vector rows are gone is re-embedded by a reindex. The
    /// rows it writes are filed at the capture date, because the record has
    /// one and the reindex has no other date to use.
    @Test("G2: reindex re-creates a rowless item's vectors at the capture date")
    func g2ReindexOfRowlessItemKeepsCaptureDate() async throws {
        let storage = try await runBlockingTestWork { try makeScratchStorage() }
        let engine = try await CorpusContentEngine(standaloneOn: storage, models: [.default])
        try await engine.ingest("rowless item corpus row alpha harbour",
                                contentID: "a", now: FiledInstant.file)
        let seeded = try await Self.filedVectorRows(storage, itemID: "a")
        try #require(!seeded.isEmpty, "ingest wrote no vector rows for a")

        // Remove every row of item a, for each model that wrote one.
        for model in Set(seeded.map(\.modelID)) {
            try await engine.sharedVectorStore.deleteAllVectors(itemID: "a", modelID: model)
        }
        try #require(try await Self.filedVectorRows(storage, itemID: "a").isEmpty,
                     "the test could not remove a's rows")

        try await engine.reindex(now: FiledInstant.write)

        let rows = try await Self.filedVectorRows(storage, itemID: "a")
        try #require(!rows.isEmpty, "reindex did not re-create a's vector rows")
        let wrong = Self.misfiled(rows, expected: FiledInstant.fileMillis)
        #expect(wrong.isEmpty,
                "\(wrong.count) of \(rows.count) re-created rows for a are not filed at the capture date: \(wrong)")
    }

    /// G2, attached half. The canonical content lives in its own store, outside
    /// the engine's storage: a `CorpusDocumentStore` on a separate database,
    /// which captured the record at the old instant through its public `put`.
    /// The engine has no vector row for the item. The index call runs at a much
    /// later instant, and every row it writes is filed at the source's capture
    /// date, which the engine can learn only from the record the source returns.
    @Test("G2 (attached): indexing a rowless attached record files every row at its source's date")
    func g2AttachedIndexFilesAtSourceDate() async throws {
        let sourceStorage = try makeScratchStorage()
        try await sourceStorage.migrate(to: CorpusDocumentStore.schemaDeclaration)
        let source = CorpusDocumentStore(storage: sourceStorage)
        try await source.put("attached rowless record harbour ferry tide",
                             id: "drawer-a", now: FiledInstant.file)
        // Precondition: the source stored the old capture time.
        #expect(try await documentCreatedAtMillis(sourceStorage, id: "drawer-a") == FiledInstant.fileMillis)

        let storage = try await runBlockingTestWork { try makeScratchStorage() }
        let configuration = try CorpusContentConfiguration(
            mode: .attached, indexUnit: .wholeContent)
        let engine = try await CorpusContentEngine(
            storage: storage, configuration: configuration, source: source,
            models: [.deterministic, .randomIndexing(provider: RandomIndexingProvider())])
        try #require(try await Self.filedVectorRows(storage, itemID: "drawer-a").isEmpty,
                     "the engine already holds rows for drawer-a")

        try await engine.indexContent(id: "drawer-a", now: FiledInstant.write)

        let rows = try await Self.filedVectorRows(storage, itemID: "drawer-a")
        try #require(!rows.isEmpty, "indexContent wrote no vector rows for drawer-a")
        let wrong = Self.misfiled(rows, expected: FiledInstant.fileMillis)
        #expect(wrong.isEmpty,
                "\(wrong.count) of \(rows.count) rows for drawer-a are not filed at the source's date \(FiledInstant.fileMillis): \(wrong)")
    }
}
