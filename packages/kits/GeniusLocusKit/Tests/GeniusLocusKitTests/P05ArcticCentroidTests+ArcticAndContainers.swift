// P05ArcticCentroidTests+ArcticAndContainers.swift
// P05ArcticCentroidTests: centroid filing instants, direct Arctic search, container suggestions and centroid lifecycle (suite declared in P05ArcticCentroidTests.swift).

import CorpusKit
import Foundation
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import SQLite3
import QueueKit
import SubstrateTypes
@testable import SynapseKit
import Testing
import GeniusLocusKitTestSupport
@testable import GeniusLocusKit

extension P05ArcticCentroidTests {
    // slow: provisions a SQLite estate and the three sources required by the centroid publication floor.
    @Test("container vector filing preserves the caller's full millisecond instant", .scratchDirectory)
    func containerCentroidFilingPreservesCallerInstant() async throws {
        let url = TestScratch.directory.appendingPathComponent("centroid-filing.sqlite3")
        let newDatabase = try newEstateDatabase(at: url)
        let storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .sqlite(url: url, busyTimeout: 5.0)))
        let kit = GeniusLocusKit()
        let handle = try await kit.provision(newDatabase: newDatabase, storage: storage,
            owner: OwnerCredentials(ownerIdentifier: "centroid-filing-tests"),
            params: EstateProvisionParams(estateName: "Centroid filing instant", kind: .glk,
                zoomWindowLow: 1, zoomWindowHigh: 10, frameworkProfile: "KnowledgeWork",
                syncMode: .none, lifetime: .ephemeral), embeddingModels: [.deterministic], now: fixedReferenceTime)
        let vectors = try #require(await kit.vectorStores[handle])
        let encoder = P05FixedEncoder()
        await kit.registerSpanEncoder(encoder, for: handle)
        let now = Date(timeIntervalSince1970: 1_700_000_000.123)
        var ids: [String] = []
        // Three distinct sources are the minimum cohort that publishes a container centroid.
        for i in 0..<3 {
            let text = "centroid filing source \(i) with enough words to hold a stored span"
            let drawer = try await kit.capture(handle, CaptureFrame(content: text, channel: .typed,
                room: "filing", latticeAnchor: .udc("000"), addedBy: "p05-tests",
                embeddingModelID: "p05-fixed", sensitivity: .normal, wing: "engineering"), now: now.addingTimeInterval(TimeInterval(i)))
            try await vectors.writeSpanVectors(itemID: drawer.id, modelID: encoder.spec.modelID,
                modelVersion: "1.0", spans: [SpanVectorInput(index: 0, int8: [10, 20], scale: 0.1,
                    startWord: 0, endWord: 8, contentVersion: SpanContentVersion.fnv1a64(text))],
                filedAt: now)
            ids.append(drawer.id)
        }
        try await kit.foldContainerCentroidSources(handle, sourceIDs: ids, freshlyEncoded: true, now: now)

        // A separate SQLite read pins the stored TEXT, not a decoded timestamp round trip.
        var db: OpaquePointer?
        let opened = try SQLiteOpen.sqliteOpenV2(url.path, &db, SQLITE_OPEN_READONLY, nil)
        defer { sqlite3_close(db) }
        try #require(opened == SQLITE_OK)
        var statement: OpaquePointer?
        try #require(sqlite3_prepare_v2(db, "SELECT filed_at FROM vectors WHERE kind = 3", -1,
                                      &statement, nil) == SQLITE_OK)
        defer { sqlite3_finalize(statement) }
        var filings: [String] = []
        var step = sqlite3_step(statement)
        while step == SQLITE_ROW {
            #expect(sqlite3_column_type(statement, 0) == SQLITE_TEXT)
            let text = try #require(sqlite3_column_text(statement, 0))
            filings.append(String(cString: text))
            step = sqlite3_step(statement)
        }
        try #require(step == SQLITE_DONE)
        try #require(!filings.isEmpty, "the real GLK fold must publish container vectors")
        for filing in filings {
            #expect(filing == "2023-11-14T22:13:20.123Z")
        }
        try await kit.close(handle)
    }

    @Test("Q01 searches admitted serving spans outside the lexical candidate lane")
    func arcticSearchReturnsParaphraseAndHydratesCurrentEvidence() async throws {
        let env = try await p05Environment()
        let read = try await env.kit.queryArcticSignal(env.handle, query: env.fixture.query, limit: 16)
        #expect(read.resultKind == "sources")
        #expect(read.readReceipt.availability == "available")
        #expect(read.readReceipt.resolvedModelID == "arctic-test-w60")
        #expect(read.readReceipt.representation == "arctic-int8-span")
        let target = try #require(env.captured["worker-lease"])
        #expect(read.items.contains { $0.id == target.drawer.id && $0.content == target.source.text },
                "the paraphrase is found from stored Arctic spans and hydrated from its current source")
        let targetRank = try #require(read.items.firstIndex { $0.id == target.drawer.id })
        let lexicalDecoy = try #require(env.captured["lexical-decoy"])
        let decoyRank = try #require(read.items.firstIndex { $0.id == lexicalDecoy.drawer.id })
        #expect(targetRank < decoyRank,
                "the paraphrase outranks the exact-query lexical decoy in the direct stored-span lane")
        #expect(read.items.allSatisfy { !$0.content.contains("Restricted incident") && !$0.content.contains("Secret process") })
        #expect(read.readReceipt.generation != nil)
    }


    @Test("Q04 suggests useful room and wing containers with authorized source evidence")
    func q04ReturnsCentroidSuggestionsAndRepresentativeMemories() async throws {
        let env = try await p05Environment()
        let build = try await env.kit.rebuildContainerCentroids(env.handle, now: env.now)
        #expect(build.published >= 3, "eligible room and wing folds are published")
        let read = try await env.kit.queryContainerSignal(env.handle,
            query: env.fixture.query, limit: 8)
        #expect(read.resultKind == "containers")
        #expect(read.readReceipt.availability == "available")
        #expect(read.readReceipt.resolvedModelID == "arctic-test-w60")
        #expect(read.readReceipt.generation == String(build.spanGeneration),
                "container suggestions are pinned to the active stored-span generation")
        #expect(read.items.allSatisfy { $0.container != nil })
        let evidence = read.items.compactMap(\.container)
        #expect(evidence.contains { $0.distinctSourceCount == 3 && $0.spanCount == 7 },
                "the recovery room reports three admitted sources and seven stored spans")
        #expect(evidence.contains { $0.distinctSourceCount == 4 && $0.spanCount == 5 },
                "the operations room reports its distinct-source and span coverage")
        #expect(evidence.contains { $0.distinctSourceCount == 9 && $0.spanCount == 18 },
                "the wing fold combines its rooms from additive span sums/counts")
        #expect(!evidence.contains { $0.distinctSourceCount == 2 },
                "a room with six spans from two sources stays below the source privacy floor")
        #expect(read.items.contains { item in
            guard let metadata = item.container,
                  metadata.distinctSourceCount == 3, metadata.spanCount == 7 else { return false }
            return metadata.representativeSources.contains { $0.content.contains("lease watcher") }
        }, "the matching recovery container carries its own representative memory")
        let recoveryIndex = try #require(read.items.firstIndex {
            $0.container?.distinctSourceCount == 3 && $0.container?.spanCount == 7
        })
        let operationsIndex = try #require(read.items.firstIndex {
            $0.container?.distinctSourceCount == 4 && $0.container?.spanCount == 5
        })
        #expect(recoveryIndex < operationsIndex,
                "the directly relevant recovery room ranks ahead of the operations room")
        #expect(evidence.flatMap(\.representativeSources).allSatisfy {
            !$0.content.contains("Restricted incident") && !$0.content.contains("Secret process")
        })
    }

    @Test("source rewrites, expunge and rebin invalidate only changed centroid evidence")
    func sourceAndContainerLifecycleKeepsSiblingEvidence() async throws {
        let env = try await p05Environment()
        let firstBuild = try await env.kit.rebuildContainerCentroids(env.handle, now: env.now)
        let baseline = try await env.kit.queryContainerSignal(env.handle,
            query: env.fixture.query, limit: 16)
        let generation = firstBuild.spanGeneration
        let recovery = try #require(baseline.items.first {
            $0.container?.distinctSourceCount == 3 && $0.container?.spanCount == 7
        })
        let operations = try #require(baseline.items.first {
            $0.container?.distinctSourceCount == 4 && $0.container?.spanCount == 5
        })

        // A kind-3 shadow row without a checkpoint CAS must never replace the serving row.
        try await env.vectorStore.upsertContainerVector(nodeID: recovery.id,
            spanModelID: firstBuild.modelID, spanGeneration: generation,
            revision: "unpublished-shadow", modelVersion: "1.0",
            coefficients: [0, 1], now: env.now.addingTimeInterval(1))
        let afterShadow = try await env.kit.queryContainerSignal(env.handle,
            query: env.fixture.query, limit: 16)
        let stillRecovery = try #require(afterShadow.items.first { $0.id == recovery.id })
        #expect(stillRecovery.score == recovery.score &&
            stillRecovery.container?.distinctSourceCount == recovery.container?.distinctSourceCount &&
            stillRecovery.container?.spanCount == recovery.container?.spanCount,
                "a shadow vector without checkpoint publication leaves the old serving centroid selected")
        do {
            _ = try await env.kit.rebuildContainerCentroids(env.handle,
                now: env.now.addingTimeInterval(1), maxSources: 1)
            #expect(Bool(false), "an over-budget rebuild must fail before checkpoint publication")
        } catch is CancellationError {
            let afterFailedBuild = try await env.kit.queryContainerSignal(env.handle,
                query: env.fixture.query, limit: 16)
            let preserved = try #require(afterFailedBuild.items.first { $0.id == recovery.id })
            #expect(preserved.container?.spanCount == recovery.container?.spanCount,
                    "a failed rebuild keeps the last serving checkpoint readable")
        }

        let compiler = try #require(env.captured["compiler-build"])
        _ = try await env.kit.expunge(env.handle, ExpungeFrame(rowID: compiler.drawer.id,
            reason: "P05 centroid lifecycle", confirmation: true), now: env.now)
        let afterExpunge = try await env.kit.queryContainerSignal(env.handle,
            query: env.fixture.query, limit: 16)
        #expect(!afterExpunge.items.contains { $0.id == operations.id && $0.container?.distinctSourceCount == 4 },
                "the operations fold is refused while its published source revision is stale")
        let siblingRecovery = try #require(afterExpunge.items.first { $0.id == recovery.id })
        #expect(siblingRecovery.container?.distinctSourceCount == 3,
                "an unrelated room remains admitted while the operations room is dirty")
        _ = try await env.kit.rebuildContainerCentroids(env.handle,
            now: env.now.addingTimeInterval(2))
        let afterExpungeRebuild = try await env.kit.queryContainerSignal(env.handle,
            query: env.fixture.query, limit: 16)
        #expect(afterExpungeRebuild.items.contains { $0.id == operations.id &&
            $0.container?.distinctSourceCount == 3 && $0.container?.spanCount == 4 },
                "the expunged room is republished from its three live sources")

        _ = try await env.locus.rebinRoom(wing: "engineering", room: "recovery",
            now: env.now.addingTimeInterval(3))
        let afterRebin = try await env.kit.queryContainerSignal(env.handle,
            query: env.fixture.query, limit: 16)
        #expect(!afterRebin.items.contains { $0.id == recovery.id },
                "the prior recovery room container is invalid after its membership changes")
        #expect(afterRebin.items.contains { $0.id == operations.id &&
            $0.container?.distinctSourceCount == 3 && $0.container?.spanCount == 4 },
                "rebinning recovery retains the unchanged operations sibling")

        let rewritten = try #require(env.captured["worker-lease"])
        _ = try await env.kit.capture(env.handle, CaptureFrame(
            content: env.fixture.rewrite.text, channel: .typed, room: rewritten.room,
            latticeAnchor: .udc("000"), addedBy: "p05-tests", embeddingModelID: "p05-fixed",
            sensitivity: .normal, lineageID: UUID(uuidString: rewritten.source.id), wing: "engineering"), now: env.now.addingTimeInterval(TimeInterval(env.captured.count)))
        let arcticAfterRewrite = try await env.kit.queryArcticSignal(env.handle,
            query: env.fixture.query, limit: 16)
        #expect(!arcticAfterRewrite.items.contains { $0.id == rewritten.drawer.id },
                "the old source and its old stored spans are not returned after rewrite")
        #expect(arcticAfterRewrite.items.allSatisfy { !$0.content.contains("lease watcher") },
                "old span evidence cannot hydrate superseded source text")

        let rebuilt = try await env.kit.rebuildContainerCentroids(env.handle,
            now: env.now.addingTimeInterval(4))
        #expect(rebuilt.retired + rebuilt.withheld >= 1, "changed and undersized containers are retired or withheld")
        let final = try await env.kit.queryContainerSignal(env.handle,
            query: env.fixture.query, limit: 16)
        #expect(!final.items.contains { $0.container?.distinctSourceCount == 3 && $0.container?.spanCount == 7 },
                "rewriting a member removes the old three-source/seven-span fold")
        #expect(final.items.contains { $0.id == operations.id &&
            $0.container?.distinctSourceCount == 3 && $0.container?.spanCount == 4 },
                "the unaffected operations room is rebuilt from its three remaining sources")
        #expect(final.items.contains { $0.id == siblingRecovery.id } == false,
                "rebin-created recovery membership is independently evaluated after rewrite")
    }
}
