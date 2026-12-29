// CorpusContentEngine+Slot.swift
// One embedding slot of the engine and the basis-generation digests it carries.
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
    package struct Slot {
        package var provider: any EmbeddingProvider
        let freshBasisBlob: Data?
        var countsAccumulator: (any TrainableEmbeddingBasis)?
        var countsDocumentCount: Int
        /// Hashes of vocabulary terms first observed after the published
        /// counts generation. Persisted inside identity-scoped references, so
        /// repeated revisions and reopen reconstruct the same monotonic set
        /// without mutating the frozen provider counts blob.
        var growthTermDigests: Set<String> = []
        /// Governor-facing vocabulary-growth anchor: persisted on the counts
        /// row in the same transaction as every reference mutation so the
        /// threshold decision is restart-deterministic.
        var countsVocabAnchor: Int = 0
        /// The basis-generation anchor stamped into coverage rows: for
        /// trainable slots the SHA-256 of the persisted basis blob (empty
        /// string while untrained); for stateless slots a constant derived
        /// from the model version (their representation never regenerates).
        var basisDigest: String
    }

    /// A trainable slot with no trained basis yet carries this digest;
    /// coverage rows are never written under it.
    static let untrainedDigest = ""

    /// The stateless-slot digest: the representation is a pure function of
    /// the model version, so the version IS the generation.
    static func statelessDigest(modelVersion: String) -> String {
        "stateless@\(modelVersion)"
    }
}
