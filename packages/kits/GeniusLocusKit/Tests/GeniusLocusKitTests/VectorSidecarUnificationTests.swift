// VectorSidecarUnificationTests.swift
// F3: one shared dense VectorStore and its `.vec` sidecar on the derived-accelerator
// flush. Design notes are in HydrateRoundTripTests.swift.

import Testing
import Foundation
import EngramLib
import LocusKit
import CorpusKit
import SynapseKit
import PersistenceKitSQLite
@testable import GeniusLocusKit

// MARK: - Vector sidecar persistence + VectorStore unification (F3)

/// F3: the estate has ONE dense VectorStore (Corpus owns it; GLK borrows it), and
/// its resident-array `.vec` sidecar is persisted on the derived-accelerator flush
/// so a cold restart loads it instead of rebuilding from a full table scan.
@Suite("GLK vector sidecar persistence + unification", .scratchDirectory)
struct VectorSidecarUnificationTests {

    /// The GLK scored-recall vector lane is Corpus's single shared instance — not a
    /// second VectorStore over the same `vectors` table.
    @Test
    func standaloneVectorStoreIsCorpusSharedInstance() async throws {
        let owner = OwnerCredentials(ownerIdentifier: "owner-f3-unify")
        let (sqlite, url) = try makeHydrateSQLiteStorage()
        defer { removeSQLiteFiles(at:url) }

        _ = try await LocusKit.Estate.create(storage: sqlite, owner: owner, now: fixedReferenceTime)
        let kit = GeniusLocusKit()
        // Temp-dir SQLite counts as durable, so the backend-keyed default
        // would mint into the real login keychain — keep test identities in
        // memory.
        let handle = try await kit.open(
            storage: sqlite, owner: owner,
            identityKeyStore: InMemoryEstateIdentityKeyStore(), now: fixedReferenceTime)
        try await EstateFormatStore(storage: sqlite).stamp(.current, now: hydrateReferenceTime)
        try await kit.wireGLKSubstores(for: handle, backingStorage: sqlite, now: hydrateReferenceTime)

        let glkVS = await kit.vectorStores[handle]
        let corpus = await kit.corpusKits[handle]
        #expect(glkVS != nil)
        #expect(corpus != nil)
        // Identity: the registered scored-recall store IS Corpus's shared store.
        let shared = await corpus?.sharedVectorStore
        #expect(shared === glkVS)
    }

    /// `defaultSidecarURL` derives a `.vec` path beside the estate SQLite file,
    /// and the derived-accelerator flush writes it to disk after a vector write.
    @Test
    func vectorSidecarPersistsOnDerivedAcceleratorFlush() async throws {
        let owner = OwnerCredentials(ownerIdentifier: "owner-f3-sidecar")
        let (sqlite, url) = try makeHydrateSQLiteStorage()
        defer { removeSQLiteFiles(at:url) }

        let sidecar = VectorStore.defaultSidecarURL(for: sqlite)
        #expect(sidecar != nil)
        #expect(sidecar?.pathExtension == "vec")
        defer { if let s = sidecar { try? FileManager.default.removeItem(at: s) } }

        _ = try await LocusKit.Estate.create(storage: sqlite, owner: owner, now: fixedReferenceTime)
        let kit = GeniusLocusKit()
        // Temp-dir SQLite counts as durable, so the backend-keyed default
        // would mint into the real login keychain — keep test identities in
        // memory.
        let handle = try await kit.open(
            storage: sqlite, owner: owner,
            identityKeyStore: InMemoryEstateIdentityKeyStore(), now: fixedReferenceTime)
        try await EstateFormatStore(storage: sqlite).stamp(.current, now: hydrateReferenceTime)
        try await kit.wireGLKSubstores(for: handle, backingStorage: sqlite, now: hydrateReferenceTime)

        let vs = await kit.vectorStores[handle]
        #expect(vs != nil)
        // Write one binary vector through the shared store, then flush via the
        // derived-accelerator persist point.
        try await vs?.addVector(
            itemID: "f3-item-1",
            engram: Engram(blocks: 0b1011, 0, 0, 0),
            modelID: "test-model",
            modelVersion: "v1",
            filedAt: hydrateReferenceTime
        )
        try await kit.rebuildDerivedAccelerators(for: handle, now: hydrateReferenceTime)

        // The sidecar now exists on disk beside the estate database.
        if let s = sidecar {
            #expect(FileManager.default.fileExists(atPath: s.path))
        }
    }
}
