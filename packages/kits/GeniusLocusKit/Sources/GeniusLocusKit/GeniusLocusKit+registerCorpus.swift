// GeniusLocusKit+registerCorpus.swift
//
// Registering an estate's `CorpusContentEngine`.
// Part of the GeniusLocusKit actor; its stored state is in GeniusLocusKit.swift.

import ConvergenceKit
import CorpusKit
import CorpusKitProviders
import FactExtractionKit
import LatticeLib
import Foundation
import MootProductIdentity
import OSLog
import LocusKit
import PersistenceKit
import QueueKit
import SubstrateML
import SubstrateTypes
import SynapseKit

public extension GeniusLocusKit {

    /// Register a `CorpusContentEngine` for the given estate handle.
    ///
    /// The RecallDirector reads this registry to drive the BM25 and embedding
    /// lanes in `corpusOnly` and `hybrid` recall. The engine must be attached
    /// with the `.wholeContent` index unit, so it keys every derived row by
    /// `Drawer.id` and hits hydrate directly with no translation join.
    ///
    /// Re-registering with a different engine for the same handle replaces the
    /// existing entry. Call with `close(_:)` semantics to drop the reference.
    ///
    /// - Parameters:
    ///   - corpus: The engine for BM25 and embedding recall.
    ///   - handle: The estate this engine is associated with. Must be open.
    /// - Throws: `GeniusLocusKitError.corpusModeViolation` when the engine is
    ///   not attached with `.wholeContent`; the check runs before any write, so
    ///   a corpus already registered for `handle` stays registered.
    func registerCorpus(_ corpus: CorpusContentEngine, for handle: EstateHandle) async throws {
        try requireAttachedWholeContent(mode: corpus.engineMode.mode, indexUnit: corpus.engineMode.indexUnit)
        // A recall's cached fetch never outlives this write: bumped at entry and exit.
        bumpRecallGeneration(handle)
        defer { bumpRecallGeneration(handle) }
        corpusKits[handle] = corpus
        await installWingLexiconMutationObserver(handle, corpus: corpus)
    }
}
