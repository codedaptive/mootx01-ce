// CorpusVectorStoreLookup.swift
//
// The one lookup through which every CorpusKit opener holds its VectorStore.
// `Corpus` (both initialisers) and `CorpusContentEngine.init` call it, so every
// opener over one storage instance resolves to one store.

import Foundation
import PersistenceKit
import SynapseKit

/// Resolves a CorpusKit opener's VectorStore through SynapseKit's shared-per-storage
/// lookup, `VectorStore.shared(for:sidecarURL:)`.
///
/// The registry is keyed on the storage INSTANCE, not on the database path. Two
/// `Storage` objects over one file are two keys and two stores. A VectorStore keeps
/// per-instance caches and an open-publish guard over its storage, so two stores
/// over one storage cannot see each other's commits. Every CorpusKit opener over one
/// storage instance must therefore hold the same store.
enum CorpusVectorStoreLookup {

    static func shared(storage: any Storage, sidecarURL: URL?) throws -> VectorStore {
        let classStorage = try corpusStorageInstance(storage)
        do {
            return try VectorStore.shared(for: classStorage, sidecarURL: sidecarURL)
        } catch let error as SynapseKitError {
            throw sharedStoreOpenError(error)
        }
    }
}
