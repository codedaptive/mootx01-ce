// GeniusLocusKit+wireGLKSubstores.swift
//
// `wireGLKSubstores`: the full GLK wiring of a served estate.
// Part of the estate lifecycle; the design contract is in EstateLifecycle.swift.

import Foundation
import MootProductIdentity
import IntellectusLib
import OSLog
import CorpusKit
import CorpusKitProviders
import LocusKit
import PersistenceKit
import SubstrateML
import SynapseKit

public extension GeniusLocusKit {

    /// Convenience wrapper that wires a served estate as a full GLK composition.
    ///
    /// The serve entry points open a durable SQLite estate and want the complete
    /// semantic layer (Corpus + VectorStore + encode queue) without needing to
    /// reference `EstateKind`. Equivalent to `wireSubstores(for:kind: .glk …)`.
    /// The wiring reads no clock: the caller supplies the instant.
    ///
    /// - Parameters:
    ///   - handle: The open estate handle to wire.
    ///   - backingStorage: The estate's storage (Corpus + VectorStore are built on it).
    ///   - embeddingModels: The recall ensemble. Defaults to the canonical
    ///     five-signal ensemble.
    ///   - frozen: True for a frozen (read-only) open: the estate opens with
    ///     its ledger version's schema, and no provider reconciliation, encoder
    ///     seeding, encode rider or ingest queue mount happens.
    ///   - now: The caller's instant, used for provider reconciliation, the
    ///     centroid-born-empty notes and the room-rollup recovery stamp.
    /// - Throws: A storage/schema error if a sub-store cannot be opened.
    func wireGLKSubstores(
        for handle: EstateHandle,
        backingStorage: any Storage,
        embeddingModels: [EmbeddingModel] = CorpusEnsemble.defaultEnsemble(),
        frozen: Bool = false,
        now: Date
    ) async throws {
        try await wireSubstores(
            for: handle, kind: .glk,
            backingStorage: backingStorage, embeddingModels: embeddingModels, frozen: frozen,
            now: now)
    }
}
