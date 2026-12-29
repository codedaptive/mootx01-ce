// openRetrainEstate.swift
//
// The SQLite GLK estate the resident-retrain suite opens (`DutyStreamReclaimTests`):
// with `owed`, a wired corpus of 25 structurally indexed documents on a basis
// never trained, so a retrain is owed; without it, a locus-only estate with no
// corpus, so none is.

import CorpusKit
import Foundation
import LocusKit
import PersistenceKit
import PersistenceKitSQLite
import Testing
import GeniusLocusKit

/// An estate whose basis retrain is owed (an untrained corpus), or one with no corpus and no retrain owed.
public func openRetrainEstate(_ root: URL, owed: Bool, now: Date) async throws -> (GeniusLocusKit, EstateHandle) {
    let (initial, initialHandle) = try await openDrainEstate(root, drawers: 0, now: now)
    try await initial.close(initialHandle)
    let storage = try SQLiteStorage(configuration: EstateConfiguration(
        estateID: UUID(), backend: .sqlite(url: root.appendingPathComponent("estate.sqlite")), encryptionConfig: .plaintext))
    let kit = GeniusLocusKit()
    let handle = try await kit.open(storage: storage, owner: OwnerCredentials(ownerIdentifier: "drain-checkpoint"),
                                    identityKeyStore: InMemoryEstateIdentityKeyStore(), now: now)
    if owed {
        try await kit.wireGLKSubstores(for: handle, backingStorage: storage, now: now)
        let frames = (0..<25).map { i in
            CaptureFrame(content: "orchard passage \(i) harbor tide lantern",
                channel: .typed, room: "growth", latticeAnchor: .udc("000"),
                addedBy: "drain", embeddingModelID: "deterministic", sensitivity: .normal, wing: "bench")
        }
        let drawers = try await kit.captureBatch(handle, frames, now: now)
        let corpus = try #require(await kit.corpusKits[handle])
        for drawer in drawers {
            try #require(try await corpus.indexContentStructural(id: drawer.id, now: now))
        }
    }
    return (kit, handle)
}
