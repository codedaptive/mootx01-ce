// CorpusContentEngine+StandaloneIngest.swift
// Standalone conveniences: constructors, put-and-index ingest and content-ID validation.
import EngramLib
import Foundation
import MootProductIdentity
import IntellectusLib
import OSLog
import PersistenceKit
import PersistenceKitSQLite
import QueueKit
import SubstrateTypes
import SynapseKit
import Synchronization

extension CorpusContentEngine {
    /// STANDALONE convenience: construct a whole-content standalone engine
    /// that OWNS its canonical documents (a `CorpusDocumentStore` over the
    /// same storage). The complete put→index→recall standalone surface in
    /// one constructor.
    public init(
        standaloneOn storage: any Storage,
        models: [EmbeddingModel] = [.default]
    ) async throws {
        let configuration = try CorpusContentConfiguration(mode: .standalone, indexUnit: .wholeContent)
        try await CorpusSchemaGate.openCurrent(
            storage: storage,
            declarations: CorpusSchemaGate.engineDeclarations(configuration),
            formerKitIDs: CorpusSchemaGate.vectorFormerKitIDs)
        try await self.init(
            storage: storage, configuration: configuration,
            source: CorpusDocumentStore(storage: storage), models: models)
    }

#if CORPUSKIT_STANDALONE_PASSAGES
    /// STANDALONE SDK convenience with an explicit database-bound index-unit
    /// policy. Direct CorpusKit consumers enable the `StandalonePassages`
    /// package trait and select `.wholeContent` or a token window + overlap.
    /// This initializer is absent from GLK/MOOTx01 builds.
    public init(
        standaloneOn storage: any Storage,
        indexUnit: CorpusIndexUnitPolicy,
        models: [EmbeddingModel] = [.default]
    ) async throws {
        let configuration = try CorpusContentConfiguration(mode: .standalone, indexUnit: indexUnit)
        try await CorpusSchemaGate.openCurrent(
            storage: storage,
            declarations: CorpusSchemaGate.engineDeclarations(configuration),
            formerKitIDs: CorpusSchemaGate.vectorFormerKitIDs)
        try await self.init(
            storage: storage, configuration: configuration,
            source: CorpusDocumentStore(storage: storage), models: models)
    }
#endif

    /// STANDALONE convenience: put canonical text and index it in one call.
    /// Attached mode rejects content mutation through CorpusKit
    /// (`attachedModeViolation`) — removal/authorship authority there is the
    /// GLK/LocusKit verb surface.
    public func ingest(_ text: String, contentID: CorpusContentID, now: Date) async throws {
        try await ingest(text, denseCompositionText: nil, contentID: contentID, now: now)
    }

    /// STANDALONE convenience with dual-text support: put canonical text
    /// plus an optional dense-composition text and index in one call.
    ///
    /// `denseCompositionText` is stored in the document store's `dense_text`
    /// column (NULL when nil) and carried in every subsequent
    /// `source.record(for:)` call so retrain and reindex paths can recompose
    /// the dense vector without external input (recomposability rule).
    ///
    /// BM25/lexical indexing uses `text` plus the ssc_facts supplement; the
    /// vector lanes embed `denseCompositionText` when non-nil, else `text`.
    public func ingest(
        _ text: String, denseCompositionText: String?,
        contentID: CorpusContentID, now: Date
    ) async throws {
        guard configuration.allowsContentMutation,
              let store = source as? CorpusDocumentStore else {
            throw CorpusKitError.attachedModeViolation(
                "content mutation through CorpusKit is standalone-only — attached "
                + "content changes flow through the canonical store's own verbs")
        }
        try validate(id: contentID)
        guard !text.isEmpty else { return }
        _ = try await store.put(text, denseCompositionText: denseCompositionText,
                                id: contentID, now: now)
        try await indexContent(id: contentID, now: now)
    }

    // MARK: - Content validation

    package func validate(id: CorpusContentID) throws {
        guard !id.isEmpty, !id.contains(IndexUnitIdentity.reservedSeparator) else {
            throw CorpusKitError.invalidConfiguration(
                "content IDs must be non-empty and must not contain the U+001F separator")
        }
    }
}
