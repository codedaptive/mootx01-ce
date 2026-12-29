import CorpusKit
import EideticLib
import Foundation
import MootProductIdentity
import LocusKit
import OSLog
import SubstrateML

public extension GeniusLocusKit {
    /// Ingest a single drawer into the estate's Corpus (the inline path),
    /// `sourceID = drawer.id` (G4) so BM25/vector hits hydrate to this drawer.
    /// `now = drawer.filedAt` for deterministic vector filing timestamps. A
    /// no-op when no Corpus is registered.
    internal func ingestDrawerIntoCorpus(
        handle: EstateHandle,
        drawer: Drawer
    ) async throws {
        guard let corpus = corpusKits[handle] else { return }
        guard !drawer.content.isEmpty else { return }
        // The drawer row is already durably stored; the engine resolves it
        // through the LocusKit-backed adapter and indexes it under its own
        // Drawer ID (identity is direct — no chunk lane).
        try await corpus.indexContent(id: drawer.id, now: drawer.filedAt)
    }
}
