// CorpusContentEngineTests: provider publication tests. The suite and its traits are declared in CorpusContentEngineTests.swift.

import CorpusKitTestSupport
import CorpusKitProviders
import CorpusKitWholeRecordDense
import EngramLib
import Foundation
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import SQLite3
import SynapseKit
import Testing
@testable import CorpusKit

extension CorpusContentEngineTests {
    /// SPEC B-14; twin: provider_publication_preserves_post_snapshot_admission.
    @Test func providerPublicationPreservesPostSnapshotAdmission() async throws {
        let storage = try makeScratchStorage()
        let anchor = CorpusContentRecord(id: "anchor", revision: 1, digest: CorpusContentDigest.digest("publication anchor"), text: "publication anchor", filedAt: now)
        let late = CorpusContentRecord(id: "late", revision: 1, digest: CorpusContentDigest.digest("post snapshot vocabulary"), text: "post snapshot vocabulary", filedAt: now)
        let source = PublicationRaceSource(records: [anchor])
        let config = try CorpusContentConfiguration(mode: .attached, indexUnit: .wholeContent)
        let engine = try await CorpusContentEngine(storage: storage, configuration: config, source: source, models: [.randomIndexing(provider: RandomIndexingProvider())])
        try await engine.trainTrainableSlots(now: now)
        let deleted = try await storage.rowStore.delete(table: "corpus_provider_counts", where: .eq(Column(table: "corpus_provider_counts", name: "model_id"), .text("random-indexing-v1")))
        try #require(deleted == 1)
        await source.arm()
        let retrain = Task { try await engine.trainTrainableSlots(now: now.addingTimeInterval(1), force: true) }
        await source.waitForSnapshot()
        await source.add(late)
        let admission = Task { try await engine.applyChange(.upsert(id: late.id, revision: late.revision, digest: late.digest), cursor: nil, now: now.addingTimeInterval(1)) }
        await source.waitForAdmission()
        await source.releaseSnapshot()
        _ = try await retrain.value
        try await admission.value
        let counts = CorpusProviderCountsStore(storage: storage)
        #expect(try await counts.load(modelID: "random-indexing-v1", modelVersion: "1.1.0")?.documentCount == 2)
        #expect(try await counts.referenceFor(modelID: "random-indexing-v1", modelVersion: "1.1.0", contentID: late.id)?.digest == late.digest)
    }

    /// SPEC B-14; twin: provider_publication_does_not_refold_pre_snapshot_pending_admission.
    @Test func providerPublicationDoesNotRefoldPreSnapshotPendingAdmission() async throws {
        let storage = try makeScratchStorage()
        let anchor = CorpusContentRecord(id: "anchor", revision: 1, digest: CorpusContentDigest.digest("publication anchor"), text: "publication anchor", filedAt: now)
        let pending = CorpusContentRecord(id: "pending", revision: 1, digest: CorpusContentDigest.digest("pre snapshot pending vocabulary"), text: "pre snapshot pending vocabulary", filedAt: now)
        let source = PublicationRaceSource(records: [anchor])
        let config = try CorpusContentConfiguration(mode: .attached, indexUnit: .wholeContent)
        let engine = try await CorpusContentEngine(storage: storage, configuration: config, source: source, models: [.randomIndexing(provider: RandomIndexingProvider())])
        try await engine.trainTrainableSlots(now: now)
        try await engine.applyChange(.upsert(id: anchor.id, revision: anchor.revision, digest: anchor.digest), cursor: nil, now: now)
        await source.add(pending)
        await source.arm()
        let retrain = Task { try await engine.trainTrainableSlots(now: now.addingTimeInterval(1), force: true) }
        await source.waitForSnapshot()
        let admission = Task { try await engine.applyChange(.upsert(id: pending.id, revision: pending.revision, digest: pending.digest), cursor: nil, now: now.addingTimeInterval(1)) }
        await source.waitForAdmission()
        await source.releaseSnapshot()
        _ = try await retrain.value
        try await admission.value
        let counts = CorpusProviderCountsStore(storage: storage)
        #expect(try await counts.load(modelID: "random-indexing-v1", modelVersion: "1.1.0")?.documentCount == 2)
        #expect(try await counts.referenceFor(modelID: "random-indexing-v1", modelVersion: "1.1.0", contentID: pending.id) == nil)
        #expect(try await CorpusIndexStateStore(storage: storage).state(for: pending.id)?.digest == pending.digest)
        let reopened = try await CorpusContentEngine(storage: storage, configuration: config, source: source, models: [.randomIndexing(provider: RandomIndexingProvider())])
        #expect(await reopened.maintainedDocumentCount() == 2)
    }

    /// SPEC B-14; twin: provider_publication_marker_survives_reopen_before_admission.
    @Test func providerPublicationMarkerSurvivesReopenBeforeAdmission() async throws {
        let storage = try makeScratchStorage()
        let pending = CorpusContentRecord(id: "pending-reopen", revision: 1, digest: CorpusContentDigest.digest("published before delayed admission"), text: "published before delayed admission", filedAt: now)
        let source = StaticContentSource(records: [pending])
        let config = try CorpusContentConfiguration(mode: .attached, indexUnit: .wholeContent)
        let engine = try await CorpusContentEngine(storage: storage, configuration: config, source: source, models: [.randomIndexing(provider: RandomIndexingProvider())])
        try await engine.trainTrainableSlots(now: now)
        try await engine.persistCountsSnapshot(now: now.addingTimeInterval(1))
        let counts = CorpusProviderCountsStore(storage: storage)
        #expect(try await counts.referenceFor(modelID: "random-indexing-v1", modelVersion: "1.1.0", contentID: pending.id)?.isSubsumed == true)
        let reopened = try await CorpusContentEngine(storage: storage, configuration: config, source: source, models: [.randomIndexing(provider: RandomIndexingProvider())])
        #expect(try await counts.referenceFor(modelID: "random-indexing-v1", modelVersion: "1.1.0", contentID: pending.id)?.isSubsumed == true)
        try await reopened.applyChange(.upsert(id: pending.id, revision: pending.revision, digest: pending.digest), cursor: nil, now: now.addingTimeInterval(2))
        #expect(try await counts.load(modelID: "random-indexing-v1", modelVersion: "1.1.0")?.documentCount == 1)
        #expect(try await counts.referenceFor(modelID: "random-indexing-v1", modelVersion: "1.1.0", contentID: pending.id) == nil)
        #expect(await reopened.maintainedDocumentCount() == 1)
    }
}
