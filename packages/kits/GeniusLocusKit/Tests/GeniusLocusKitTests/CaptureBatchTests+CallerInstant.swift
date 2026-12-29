// CaptureBatchTests+CallerInstant.swift
// CaptureBatchTests: caller-instant stamping and the wing-lexicon fold (suite declared in CaptureBatchTests.swift).

import Testing
import Foundation
import CorpusKit
import CorpusKitProviders
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import SubstrateTypes
@testable import GeniusLocusKit
import GeniusLocusKitTestSupport

extension CaptureBatchTests {
    /// `captureBatch(_:_:now:)` stamps the caller's `now` as `filedAt` on
    /// every returned and persisted row, except a frame carrying its own
    /// `captureDate`, which keeps that instant (S-202).
    @Test
    func captureBatchStampsCallerInstant() async throws {
        let (kit, handle) = try await openEstate()
        defer { Task { try? await kit.close(handle) } }

        let importedAt = Date(timeIntervalSince1970: 1_700_000_000)
        var imported = captureFrame("batch clock imported row")
        imported.captureDate = importedAt
        let drawers = try await kit.captureBatch(handle, [
            captureFrame("batch clock first row"),
            captureFrame("batch clock second row"),
            imported,
        ], now: Self.writeInstant)
        #expect(drawers.count == 3)
        #expect(drawers[0].filedAt == Self.writeInstant)
        #expect(drawers[1].filedAt == Self.writeInstant)
        #expect(drawers[2].filedAt == importedAt)

        let persisted = Dictionary(uniqueKeysWithValues:
            try await kit.allDrawers(in: handle).map { ($0.id, $0.filedAt) })
        #expect(persisted[drawers[0].id] == Self.writeInstant)
        #expect(persisted[drawers[1].id] == Self.writeInstant)
        #expect(persisted[drawers[2].id] == importedAt)
    }

    /// The wing-lexicon fold runs at the operation's `now` in every capture
    /// route, so a frame's own `captureDate` must not reach it. The corpus
    /// indexes on its own storage, so Locus declines the source-mutation observer
    /// and the fold marks the wing dirty; the marker row's `updatedAt` is the
    /// instant the fold ran at.
    @Test
    func captureBatchFoldsWingLexiconAtCallerInstant() async throws {
        let (kit, handle) = try await openEstate()
        defer { Task { try? await kit.close(handle) } }
        let corpusStorage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let corpus = try await attachedCorpus(kit, handle, models: [.deterministic], storage: corpusStorage)
        try await kit.registerCorpus(corpus, for: handle)
        let estate = try await kit.estate(for: handle)
        #expect(await estate.hasSourceMutationObserver == false,
                "fixture: a separate corpus backing must leave no source-mutation observer")

        let importedAt = Date(timeIntervalSince1970: 1_700_000_000)
        var imported = CaptureFrame(
            content: "batch clock lexicon row", channel: .typed, room: "notes",
            latticeAnchor: .udc("100"), addedBy: "capture-batch-tests",
            embeddingModelID: "deterministic", wing: "batch-clock")
        imported.captureDate = importedAt
        let drawers = try await kit.captureBatch(handle, [imported], now: Self.writeInstant)
        #expect(drawers.first?.filedAt == importedAt, "fixture: the frame keeps its own captureDate")

        let root = try #require(try await estate.nodeStore.rootNode())
        let wing = try #require(try await estate.nodeStore.childNodes(parentId: root.id)
            .first { $0.displayName == "batch-clock" })
        let model = try WingLexiconStore.modelID(wingID: wing.id.uuidString.lowercased())
        let marker = try #require(try await CorpusProviderCountsStore(storage: corpusStorage)
            .load(modelID: model, modelVersion: "wing-lexicon-current-v1"),
            "the fold must persist a wing-lexicon dirty marker")
        #expect(marker.updatedAt == Self.writeInstant,
                "the wing-lexicon fold must run at the caller's now, not the frame's captureDate")
    }
}
