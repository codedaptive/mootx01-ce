// EncoderLaneOffTests.swift
// The encoder lane with no active encoder_models row, its once-set, and an
// unreadable registry; design notes in EncoderActivationTests.swift.

import Testing
import Foundation
import LocusKit
import CorpusKit
import CorpusKitProviders
import SynapseKit
import PersistenceKit
import PersistenceKitInMemory
import GeniusLocusKitTestSupport
@testable import GeniusLocusKit

/// Deterministic span encoder carrying the RECORDED model's spec (the
/// bundled `encoder_models` row), so the duty writes rows under the id the
/// registry names. Stands in for the real model load, which needs a model
/// directory on disk; `dim` matches the spec so the row store accepts it.
private struct RecordedRowStubEncoder: SpanEncoder {
    let spec = EncoderModelSpec(row: GeniusLocusKit.defaultEncoderModelRow(isActive: true))
    private func vector() -> [Float] {
        var v = [Float](repeating: 0, count: spec.dim)
        v[0] = 1
        return v
    }
    func encodeQuery(_ text: String) async throws -> [Float] { vector() }
    func encodeSpans(_ spans: [String]) async throws -> [[Float]] { spans.map { _ in vector() } }
}

@Suite("Encoder activation — no active encoder recorded turns the lane off", .serialized, .scratchDirectory)
struct EncoderLaneOffTests {

    private static let now = Date(timeIntervalSince1970: 1_790_000_000)

    private func spanRows(_ store: VectorStore, _ id: String, _ model: String) async throws -> [SpanVectorRow] {
        (try await store.spanVectors(itemIDs: [id], modelID: model))[id] ?? []
    }

    private func lane(_ kit: GeniusLocusKit, _ handle: EstateHandle, _ name: String) async throws -> DrainStatus {
        try #require(try await kit.drainStatuses(handle, now: Self.now).first { $0.name == name })
    }

    @Test("no active encoder_models row: retries request no model, write nothing, keep the debt, never seed")
    func noActiveEncoderRowKeepsTheLaneOff() async throws {
        let spy = SpyResolver()
        let kit = GeniusLocusKit()
        await kit.setModelDirectoryResolver(spy)
        let url = scratchURL(prefix: "glk-encoder-act")
        let newDatabase = try newEstateDatabase(at: url)
        let storage = try sqliteStorageAt(url)
        let owner = OwnerCredentials(ownerIdentifier: "encoder-lane-off")

        // 1. Provision with provider "encoder": the open seeds the bundled row.
        let handle = try await kit.provision(newDatabase: newDatabase, storage: storage, owner: owner,
                                             params: glkParams(estateName: "EncoderLaneOffEstate"), now: Self.now)
        #expect(try await kit.provisionedEmbeddingProvider(for: handle) == GeniusLocusKit.encoderProviderID)
        let registry = EncoderModelStore(storage: storage)
        #expect(try await registry.active()?.modelID == EncoderModelSeed.modelID)

        // 2. Deactivate it: the registry now records no active encoder.
        try await registry.upsert(GeniusLocusKit.defaultEncoderModelRow(isActive: false))
        try #require(try await registry.active() == nil)
        let requestedBefore = spy.requested.count

        // 3. Capture a drawer, file a fact, run the duty cycle and the fact pass.
        let frame = CaptureFrame(content: "encoder lane off drawer content", channel: .typed,
                                 room: "encoder-lane-off", latticeAnchor: .udc("000"),
                                 addedBy: "encoder-lane-off", embeddingModelID: "test-v1")
        let drawer = try await kit.capture(handle, frame, now: Self.now)
        _ = try await kit.captureKGFact(handle, id: "fact-lane-off", subject: "alpha project",
                                        predicate: "is owned by", object: "the beta team",
                                        now: Self.now)
        _ = try await kit.runSpanEncodeBatch(handle: handle, now: Self.now)
        #expect(try await kit.encodeOwedFactVectors(handle, now: Self.now) == 0)

        // 4. Lane off: nothing requested, nothing registered, nothing written.
        #expect(Array(spy.requested.dropFirst(requestedBefore)).isEmpty,
                "a retry with no active encoder recorded requests no model, got \(spy.requested)")
        #expect(await kit.registeredSpanEncoder(for: handle) == nil)
        let store = try #require(await kit.registeredVectorStore(for: handle))
        for model in [EncoderModelSpec.floor.modelID, EncoderModelSeed.modelID] {
            #expect(try await spanRows(store, drawer.id, model).isEmpty, "drawer rows under \(model)")
            #expect(try await spanRows(store, "fact-lane-off", model).isEmpty, "fact rows under \(model)")
        }
        let estate = try await kit.estate(for: handle)
        #expect(try await estate.countSpanIndexDebt() > 0, "the drawer still owes its span rows")
        #expect(try await estate.countFactVectorDebt() > 0, "the fact still owes its two vectors")
        let spanLane = try await lane(kit, handle, DrainStatus.spanEncodeName)
        let factLane = try await lane(kit, handle, DrainStatus.factVectorsName)
        #expect(spanLane.detail == "encoder off: no active encoder recorded")
        #expect(factLane.detail == "encoder off: no active encoder recorded")
        #expect(try await registry.active() == nil, "a retry never seeds the registry")

        #expect(try await kit.seedDefaultEncoderModelIfAbsent(for: handle) == true)
        await kit.activateSpanEncoderIfProvisioned(for: handle, seedIfAbsent: false)
        #expect(Array(spy.requested.dropFirst(requestedBefore)) == [EncoderModelSeed.modelID])
        #expect(try await lane(kit, handle, DrainStatus.spanEncodeName).detail == "encoder not loaded")

        // The spy has no model directory, so no encoder loads. Register a stub
        // carrying the recorded row's spec (what a successful load of that row
        // registers) and let the duty pay the debt under the recorded id.
        await kit.registerSpanEncoder(RecordedRowStubEncoder(), for: handle)
        // The provision seeds hint drawers that owe spans too; a batch is
        // `encoder_batch` drawers, so a few cycles clear the whole debt.
        var cycles = 0
        while cycles < 8, try await estate.countSpanIndexDebt() + estate.countFactVectorDebt() > 0 {
            _ = try await kit.runSpanEncodeBatch(handle: handle, now: Self.now)
            cycles += 1
        }
        #expect(try await estate.countSpanIndexDebt() == 0)
        #expect(try await estate.countFactVectorDebt() == 0)
        #expect(try await !spanRows(store, drawer.id, EncoderModelSeed.modelID).isEmpty)
        #expect(try await spanRows(store, "fact-lane-off", EncoderModelSeed.modelID).map(\.index) == [0, 1])
        #expect(try await spanRows(store, drawer.id, EncoderModelSpec.floor.modelID).isEmpty)
        #expect(try await spanRows(store, "fact-lane-off", EncoderModelSpec.floor.modelID).isEmpty)
        #expect(try await lane(kit, handle, DrainStatus.spanEncodeName).detail
                == "model: \(EncoderModelSeed.modelID)")

        try await kit.close(handle)
    }

    @Test("activation on a handle whose storage is gone registers no encoder and requests no model")
    func storageGoneRegistersNothing() async throws {
        let spy = SpyResolver()
        let kit = GeniusLocusKit()
        await kit.setModelDirectoryResolver(spy)
        let url = scratchURL(prefix: "glk-encoder-act")
        let handle = try await kit.provision(newDatabase: try newEstateDatabase(at: url), storage: try sqliteStorageAt(url),
                                             owner: OwnerCredentials(ownerIdentifier: "encoder-storage-gone"),
                                             params: glkParams(estateName: "EncoderStorageGoneEstate"), now: Self.now)
        try await kit.close(handle)
        let requestedBefore = spy.requested.count

        // Close dropped the handle's storage: the seed and the record read
        // both fail, and no substitute model is requested in their place.
        await kit.activateSpanEncoder(for: handle, seedIfAbsent: true)
        #expect(Array(spy.requested.dropFirst(requestedBefore)).isEmpty,
                "no model is requested for a handle with no storage, got \(spy.requested)")
        #expect(await kit.registeredSpanEncoder(for: handle) == nil)
    }

    @Test("lane-off once-set: one entry per open, cleared on close, never set for a handle whose storage is gone")
    func laneOffOnceSetFollowsTheOpen() async throws {
        let kit = GeniusLocusKit()
        await kit.setModelDirectoryResolver(SpyResolver())
        let url = scratchURL(prefix: "glk-encoder-act")
        let newDatabase = try newEstateDatabase(at: url)
        let owner = OwnerCredentials(ownerIdentifier: "encoder-lane-off-once")
        let initial = try await kit.provision(newDatabase: newDatabase, storage: try sqliteStorageAt(url),
                                              owner: owner, params: glkParams(estateName: "EncoderLaneOffOnceEstate"),
                                              now: Self.now)
        try await kit.close(initial)
        let storage = try sqliteStorageAt(url)
        let handle = try await kit.open(storage: storage, owner: owner,
                                        identityKeyStore: InMemoryEstateIdentityKeyStore(), now: Self.now)
        try #require(await !kit.encoderLaneOffLogged.contains(handle))
        let registry = EncoderModelStore(storage: storage)
        try await registry.upsert(GeniusLocusKit.defaultEncoderModelRow(isActive: false))
        try #require(try await registry.active() == nil)

        await kit.activateSpanEncoder(for: handle, seedIfAbsent: false)
        await kit.activateSpanEncoder(for: handle, seedIfAbsent: false)
        #expect(await kit.encoderLaneOffLogged == [handle])

        try await kit.close(handle)
        #expect(await !kit.encoderLaneOffLogged.contains(handle))

        await kit.activateSpanEncoder(for: handle, seedIfAbsent: false)
        #expect(await !kit.encoderLaneOffLogged.contains(handle),
                "a handle whose storage is gone is never recorded in the lane-off set")
    }

    @Test("a close racing an in-flight activation leaves the lane-off once-set without the closed handle")
    func closeRacingActivationLeavesNoEntry() async throws {
        let gate = RegistryFailSwitch()
        let kit = GeniusLocusKit()
        await kit.setModelDirectoryResolver(SpyResolver())
        let url = scratchURL(prefix: "glk-encoder-close-race")
        let owner = OwnerCredentials(ownerIdentifier: "encoder-close-race")
        let initial = try await kit.provision(newDatabase: try newEstateDatabase(at: url), storage: try sqliteStorageAt(url),
                                              owner: owner, params: glkParams(estateName: "EncoderCloseRaceEstate"),
                                              now: Self.now)
        try await kit.close(initial)
        let handle = try await kit.open(storage: FailingRegistryStorage(inner: try sqliteStorageAt(url), failing: gate),
                                        owner: owner, identityKeyStore: InMemoryEstateIdentityKeyStore(), now: Self.now)
        try #require(await !kit.encoderLaneOffLogged.contains(handle))

        // Park the activation inside its registry read, then close the estate
        // while it is suspended there.
        await gate.hold()
        let activation = Task { await kit.activateSpanEncoder(for: handle, seedIfAbsent: false) }
        await gate.waitForParkedRead()
        try await kit.close(handle)

        // Resume the read as a failure: the activation lands on the lane-off
        // path after close has cleared the set and dropped the storage.
        await gate.fail()
        await gate.release()
        await activation.value
        #expect(await !kit.encoderLaneOffLogged.contains(handle),
                "an activation that resumes after close never records the closed handle")
    }

    @Test("a frozen open of an estate with no active encoder row requests no model and never seeds")
    func frozenOpenWithNoActiveRowKeepsTheLaneOff() async throws {
        let url = scratchURL(prefix: "glk-encoder-act")
        let owner = OwnerCredentials(ownerIdentifier: "encoder-frozen-lane-off")
        // Provision (seeds the bundled row), switch the row off, close.
        do {
            let kit = GeniusLocusKit()
            let newDatabase = try newEstateDatabase(at: url)
            let storage = try sqliteStorageAt(url)
            let handle = try await kit.provision(newDatabase: newDatabase, storage: storage, owner: owner,
                                                 params: glkParams(estateName: "EncoderFrozenLaneOffEstate"), now: Self.now)
            try await EncoderModelStore(storage: storage)
                .upsert(GeniusLocusKit.defaultEncoderModelRow(isActive: false))
            try await kit.close(handle)
        }

        // Frozen (read-preserving) open: `wireSubstores` activates with
        // `seedIfAbsent: !frozen`, so the registry is read as it stands.
        let spy = SpyResolver()
        let kit = GeniusLocusKit()
        await kit.setModelDirectoryResolver(spy)
        let storage = try sqliteStorageAt(url)
        let handle = try await kit.open(storage: storage, owner: owner,
                                        identityKeyStore: InMemoryEstateIdentityKeyStore(), frozen: true, now: Self.now)
        try await kit.wireGLKSubstores(for: handle, backingStorage: storage,
                                       embeddingModels: [.deterministic], frozen: true, now: Self.now)

        #expect(try await kit.provisionedEmbeddingProvider(for: handle) == GeniusLocusKit.encoderProviderID)
        // The open loads no model. A build with the CrossEncoder trait CHECKS
        // the cross model's files (one resolver lookup for the cross model's
        // id, no load); no span model is requested and no scorer is resident.
        #expect(spy.requested.allSatisfy { $0 == CrossEncoderProfile.minilmL6.modelID },
                "a frozen open with no active row requests no span model, got \(spy.requested)")
        #expect(await kit.isPairScorerRegistered(for: handle) == false, "a frozen open loads no cross encoder")
        #expect(await kit.registeredSpanEncoder(for: handle) == nil)
        #expect(try await EncoderModelStore(storage: storage).active() == nil, "a frozen open never seeds")
        #expect(try await lane(kit, handle, DrainStatus.spanEncodeName).detail
                == "encoder off: no active encoder recorded")
        #expect(try await lane(kit, handle, DrainStatus.factVectorsName).detail
                == "encoder off: no active encoder recorded")
        try await kit.close(handle)
    }

    @Test("an open handle whose encoder registry cannot be read keeps the lane off and reads unreadable")
    func unreadableRegistryKeepsTheLaneOff() async throws {
        let spy = SpyResolver()
        let failing = RegistryFailSwitch()
        let kit = GeniusLocusKit()
        await kit.setModelDirectoryResolver(spy)
        let inner = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        // Provisioned over the wrapper, it is the storage the kit retains, so
        // the kit's own registry read goes through it. Reads pass until the
        // switch fails them, so the provision seeds as usual.
        let handle = try await kit.provision(newDatabase: try await newEstateDatabase(inner),
                                             storage: FailingRegistryStorage(inner: inner, failing: failing),
                                             owner: OwnerCredentials(ownerIdentifier: "encoder-unreadable"),
                                             params: glkParams(estateName: "EncoderUnreadableEstate"),
                                             embeddingModels: [.deterministic], now: Self.now)
        let requestedBefore = spy.requested.count

        await failing.fail()
        await kit.activateSpanEncoder(for: handle, seedIfAbsent: false)
        #expect(Array(spy.requested.dropFirst(requestedBefore)).isEmpty,
                "an unreadable registry requests no model, got \(spy.requested)")
        #expect(await kit.registeredSpanEncoder(for: handle) == nil)
        #expect(await kit.encoderLaneOffLogged == [handle], "an open handle's unreadable registry is recorded")
        #expect(try await lane(kit, handle, DrainStatus.spanEncodeName).detail
                == "encoder off: active encoder record unreadable")
        #expect(try await lane(kit, handle, DrainStatus.factVectorsName).detail
                == "encoder off: active encoder record unreadable")
        try await kit.close(handle)
    }
}
