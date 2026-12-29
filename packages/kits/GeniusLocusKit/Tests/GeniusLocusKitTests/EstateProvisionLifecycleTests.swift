// EstateProvisionLifecycleTests.swift
//
// TDD coverage for GLK_PROVISION_001: composition-aware estate provisioning
// and lifecycle verbs added to GeniusLocusKit.
//
// Tests cover:
//   T1  provision(.glk)       — kind-prefixed profile stored in manifest
//   T2  provision(.corpusOnly) — manifest correct, corpus wired, no vector store
//   T3  provision(.locusOnly)  — manifest correct, no sub-stores wired
//   T4  Creation only (S-234 R-3)     — re-provisioning the same storage with its first token is
//       refused: source not new
//   T5  mountState             — freshly provisioned estate is .mounted
//   T6  quiesce                — transitions mounted → quiesced; idempotent on re-call
//   T7  drain                  — transitions directly to quiesced
//   T8  destroy(.glk)          — closes estate, leaves no orphan registry entry
//   T9  destroy(.locusOnly)    — works when no sub-stores were wired, and after a manual close
//   T10 quiesce stale handle   — raises estateNotOpen
//   T11 drain stale handle     — raises estateNotOpen
//   T12 separate corpusStorage — provision mounts both stores; destroy succeeds
//   T13 provision(.glk) on SQLite — durable file path: provision + capture + recall +
//       quiesce + destroy all succeed without "no such table: chunks" (guards that
//       migrate(to:) creates the Corpus sub-store schema on a fresh SQLite file
//       without a prior open call)
//
// T1–T3 are in this file. T13 is in EstateProvisionSQLiteTests.swift. Every other suite
// is in its own file named after its suite type: EstateProvisionIdempotentTests,
// EstateMountStateTests, EstateDestroyTests, EstateProvisionErrorTests,
// EstateProvisionSeparateStorageTests, DefaultWingSeedingTests, ServePathWingSeedingTests
// and EstateDestroyCanonicalContentTests. Their shared helpers are provisionTestOwner,
// corpusOnlyParams and locusOnlyParams, each in the file of that name.

import Testing
import Foundation
import LocusKit
import GeniusLocusKitTestSupport
@testable import GeniusLocusKit

// MARK: - T1: provision(.glk) — kind-prefixed profile stored in manifest

@Suite("EstateProvision — GLK kind", .scratchDirectory)
struct EstateProvisionGLKTests {
    static let captureNow = Date(timeIntervalSince1970: 1_709_618_828)

    /// provision(.glk) returns a valid handle and stores the kind-prefixed
    /// framework profile in the manifest ("GLK:KnowledgeWork").
    @Test
    func provisionGLKStoresKindPrefixedProfile() async throws {
        let kit = GeniusLocusKit()
        let storage = makeInMemoryStorage()
        let params = glkParams()

        let handle = try await kit.provision(
            newDatabase: try await newEstateDatabase(storage),
            storage: storage,
            owner: provisionTestOwner,
            params: params, now: Self.captureNow
        )

        // The handle UUID must be valid (non-zero).
        #expect(handle.estateUUID != UUID(uuidString: "00000000-0000-0000-0000-000000000000")!)

        // The estate must be open in the registry.
        let count = await kit.openEstateCount
        #expect(count == 1)

        // Mount state must be .mounted immediately after provision.
        let state = await kit.mountState(for: handle)
        #expect(state == .mounted)

        // Read the manifest to confirm the kind-prefixed framework profile was persisted.
        let estate = try await kit.estate(for: handle)
        let manifest = try await estate.manifest
        // Kind-prefixed format: "GLK:KnowledgeWork"
        #expect(manifest.frameworkProfile == "GLK:KnowledgeWork",
            "provision must store kind-prefixed framework profile in the LocusKit manifest")
        // Estate name must round-trip.
        #expect(manifest.estateName == "TestGLK")
    }

    /// provision(.glk) wires a VectorStore for the handle. The vector store
    /// is accessible via the internal registry.
    @Test
    func provisionGLKWiresVectorStore() async throws {
        let kit = GeniusLocusKit()
        let storage = makeInMemoryStorage()
        let params = glkParams()

        let handle = try await kit.provision(
            newDatabase: try await newEstateDatabase(storage),
            storage: storage,
            owner: provisionTestOwner,
            params: params, now: Self.captureNow
        )

        // A VectorStore must be wired — access via internal registry.
        let vs = await kit.vectorStores[handle]
        #expect(vs != nil, "provision(.glk) must wire a VectorStore")
    }

    /// provision(.glk) wires a Corpus for the handle.
    @Test
    func provisionGLKWiresCorpus() async throws {
        let kit = GeniusLocusKit()
        let storage = makeInMemoryStorage()
        let params = glkParams()

        let handle = try await kit.provision(
            newDatabase: try await newEstateDatabase(storage),
            storage: storage,
            owner: provisionTestOwner,
            params: params, now: Self.captureNow
        )

        let corpus = await kit.corpusKits[handle]
        #expect(corpus != nil, "provision(.glk) must wire a Corpus")
    }

    /// provision stores zoomWindowLow and zoomWindowHigh in the manifest.
    @Test
    func provisionGLKStoresZoomWindow() async throws {
        let kit = GeniusLocusKit()
        let storage = makeInMemoryStorage()
        let params = EstateProvisionParams(
            estateName: "ZoomTest",
            kind: .glk,
            zoomWindowLow: 3,
            zoomWindowHigh: 12,
            frameworkProfile: "ZoomProfile",
            syncMode: .none,
            lifetime: .ephemeral
        )

        let handle = try await kit.provision(
            newDatabase: try await newEstateDatabase(storage),
            storage: storage,
            owner: provisionTestOwner,
            params: params, now: Self.captureNow
        )
        let estate = try await kit.estate(for: handle)
        let manifest = try await estate.manifest
        #expect(manifest.zoomWindowLow == 3,
            "provision must store zoomWindowLow in the manifest")
        #expect(manifest.zoomWindowHigh == 12,
            "provision must store zoomWindowHigh in the manifest")
    }
}

// MARK: - T2: provision(.corpusOnly) — manifest correct, corpus wired, no vector store

@Suite("EstateProvision — CorpusOnly kind", .scratchDirectory)
struct EstateProvisionCorpusOnlyTests {

    @Test
    func provisionCorpusOnlyStoresKindPrefixedProfile() async throws {
        let kit = GeniusLocusKit()
        let storage = makeInMemoryStorage()
        let params = corpusOnlyParams()

        let handle = try await kit.provision(
            newDatabase: try await newEstateDatabase(storage),
            storage: storage,
            owner: provisionTestOwner,
            params: params, now: fixedReferenceTime
        )

        let estate = try await kit.estate(for: handle)
        let manifest = try await estate.manifest
        // Kind-prefixed format: "CorpusOnly:CorpusTest"
        #expect(manifest.frameworkProfile == "CorpusOnly:CorpusTest",
            "CorpusOnly provision must store CorpusOnly-prefixed profile")
    }

    @Test
    func provisionCorpusOnlyWiresCorpusButNotVectorStore() async throws {
        let kit = GeniusLocusKit()
        let storage = makeInMemoryStorage()
        let params = corpusOnlyParams()

        let handle = try await kit.provision(
            newDatabase: try await newEstateDatabase(storage),
            storage: storage,
            owner: provisionTestOwner,
            params: params, now: fixedReferenceTime
        )

        let corpus = await kit.corpusKits[handle]
        let vs = await kit.vectorStores[handle]
        #expect(corpus != nil, "CorpusOnly provision must wire a Corpus")
        #expect(vs == nil, "CorpusOnly provision must NOT wire a standalone VectorStore")
    }
}

// MARK: - T3: provision(.locusOnly) — manifest correct, no sub-stores wired

@Suite("EstateProvision — LocusOnly kind", .scratchDirectory)
struct EstateProvisionLocusOnlyTests {

    @Test
    func provisionLocusOnlyStoresKindPrefixedProfile() async throws {
        let kit = GeniusLocusKit()
        let storage = makeInMemoryStorage()
        let params = locusOnlyParams()

        let handle = try await kit.provision(
            newDatabase: try await newEstateDatabase(storage),
            storage: storage,
            owner: provisionTestOwner,
            params: params, now: fixedReferenceTime
        )

        let estate = try await kit.estate(for: handle)
        let manifest = try await estate.manifest
        #expect(manifest.frameworkProfile == "LocusOnly:MinimalProfile",
            "LocusOnly provision must store LocusOnly-prefixed profile")
    }

    @Test
    func provisionLocusOnlyWiresNoSubStores() async throws {
        let kit = GeniusLocusKit()
        let storage = makeInMemoryStorage()
        let params = locusOnlyParams()

        let handle = try await kit.provision(
            newDatabase: try await newEstateDatabase(storage),
            storage: storage,
            owner: provisionTestOwner,
            params: params, now: fixedReferenceTime
        )

        let corpus = await kit.corpusKits[handle]
        let vs = await kit.vectorStores[handle]
        #expect(corpus == nil, "LocusOnly provision must NOT wire a Corpus")
        #expect(vs == nil, "LocusOnly provision must NOT wire a VectorStore")
    }
}
