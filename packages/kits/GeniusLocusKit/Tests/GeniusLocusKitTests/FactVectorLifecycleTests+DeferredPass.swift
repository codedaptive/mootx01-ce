// FactVectorLifecycleTests+DeferredPass.swift
//
// FactVectorLifecycleTests: the deferred import tail's detached fact pass, its rerun, the no-Corpus
// exit and a close while it waits (suite declared in FactVectorLifecycleTests.swift).

import Testing
import Foundation
import CorpusKit
@testable import SynapseKit
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitTestSupport
import GeniusLocusKitTestSupport
@testable import LocusKit
@testable import GeniusLocusKit

extension FactVectorLifecycleTests {
    /// Counts encoder calls across the encoder's copies.
    private actor CallCount {
        private var calls = 0
        func next() -> Int { calls += 1; return calls }
    }

    /// The stub encoder, except that its first call (the batch call of a
    /// fact page) fails and every later call (the per-fact encode that
    /// follows) is held at its gate: a test can close the estate while the
    /// pass waits on a per-fact encode.
    private struct BatchFailsThenGatedEncoder: SpanEncoder {
        let gate: Gate
        let calls = CallCount()
        let spec = StubEncoder().spec
        func encodeQuery(_ text: String) async throws -> [Float] { StubEncoder.vector(text) }
        func encodeSpans(_ spans: [String]) async throws -> [[Float]] {
            if await calls.next() == 1 {
                throw EncoderError.inferenceFailed("the batch call fails")
            }
            await gate.wait()
            return spans.map(StubEncoder.vector)
        }
    }

    @Test("the deferred import tail pays owed facts when no drawer is missing, through a pass it keeps and reports")
    func deferredImportTailPaysFactsOnItsEarlyExit() async throws {
        let (kit, handle, store) = try await provision()
        defer { Task { try? await kit.close(handle) } }
        // Index every drawer the estate was provisioned with first, so the
        // deferred tail below finds nothing missing and takes its early exit.
        _ = try await kit.reindexMissing(handle: handle, now: Self.now, retrainTail: false)
        try await file(kit, handle, "fact-deferred")
        let gate = Gate()
        await kit.registerSpanEncoder(GatedEncoder(gate: gate), for: handle)

        let pending = try await kit.reindexMissingDeferred(handle: handle, now: Self.now)
        #expect(pending == 0, "no drawer is missing: the early exit")

        // The pass runs detached; the gate holds it inside its encode, so its
        // span must be open and its task registered now.
        let pass = try #require(await kit.factVectorPassTask(for: handle),
                                "the early exit keeps a handle on its fact pass")
        #expect(await kit.derivedRebuildActive(for: handle),
                "the fact pass is reported as a derived rebuild while it runs")
        #expect(try await rows(store, "fact-deferred").isEmpty)

        await gate.open()
        await pass.value

        #expect(try await rows(store, "fact-deferred").count == 2)
        #expect(await kit.derivedRebuildActive(for: handle) == false, "the span closes with the pass")
        #expect(await kit.factVectorPassTask(for: handle) == nil, "the finished pass drops its entry")
    }

    @Test("a tail arriving while the fact pass runs makes it walk the debt again, paying a fact behind its cursor")
    func aTailDuringThePassMakesItWalkAgain() async throws {
        let (kit, handle, store) = try await provision()
        defer { Task { try? await kit.close(handle) } }
        _ = try await kit.reindexMissing(handle: handle, now: Self.now, retrainTail: false)
        // The first fact's id sorts after the second's, so the running walk's
        // cursor (past "fact-z-first") never reaches the fact filed later:
        // only a second walk, from the lowest id, can pay it.
        try await file(kit, handle, "fact-z-first")
        let gate = Gate()
        await kit.registerSpanEncoder(GatedEncoder(gate: gate), for: handle)

        _ = try await kit.reindexMissingDeferred(handle: handle, now: Self.now)
        let pass = try #require(await kit.factVectorPassTask(for: handle))
        await gate.arrived()

        // While the pass is held inside its first walk's encode, a later
        // import files a fact (straight into the store, so no inline encode
        // waits on the gate) and its tail asks for a pass.
        try await kit.ensureKGStore(for: handle, now: Self.now).addKGFact(KGFact(
            id: "fact-a-second", subject: "second subject", predicate: "is owned by",
            object: "the beta team", sourceDrawerID: "", addedBy: "test", filedAt: Self.now))
        _ = try await kit.reindexMissingDeferred(handle: handle, now: Self.now)
        #expect(await kit.factVectorPassTask(for: handle) == pass,
                "the second tail starts no second pass; it marks the running one")

        await gate.open()
        await pass.value

        // The guard: the second tail marks the running pass to rerun
        // (`factVectorPasses[handle]?.rerun = true`). Without the mark the
        // pass ends after its first walk and this fact keeps no rows.
        #expect(try await rows(store, "fact-a-second").count == 2,
                "the rerun walk pays the fact filed while the pass ran")
        #expect(try await rows(store, "fact-z-first").count == 2)
        #expect(await kit.derivedRebuildActive(for: handle) == false, "the span closes after the rerun")
        #expect(await kit.factVectorPassTask(for: handle) == nil)
    }

    @Test("closing the estate during the fact pass drops it: no entry, no span, and no row written after")
    func closeDuringThePassDropsIt() async throws {
        let (kit, handle, store) = try await provision()
        _ = try await kit.reindexMissing(handle: handle, now: Self.now, retrainTail: false)
        try await file(kit, handle, "fact-closed")
        let gate = Gate()
        await kit.registerSpanEncoder(GatedEncoder(gate: gate), for: handle)

        _ = try await kit.reindexMissingDeferred(handle: handle, now: Self.now)
        let pass = try #require(await kit.factVectorPassTask(for: handle))
        await gate.arrived()
        #expect(await kit.derivedRebuildActive(for: handle), "precondition: the pass's span is open")

        try await kit.close(handle)

        // The guards: `close` drops the entry (`factVectorPasses[handle] =
        // nil`) and the span depth, and cancels the task
        // (`factVectorPasses[handle]?.task.cancel()`). Without the drop the
        // entry is still here; without the cancel the pass, released below,
        // writes the rows of the fact it was encoding.
        #expect(await kit.factVectorPassTask(for: handle) == nil, "close drops the pass")
        #expect(await kit.derivedRebuildActive(for: handle) == false, "close drops the span")

        await gate.open()
        await pass.value
        #expect(try await rows(store, "fact-closed").isEmpty,
                "the cancelled pass writes nothing after its encode returns")
        #expect(await kit.derivedRebuildActive(for: handle) == false,
                "the finished pass touches no span of the closed estate")
    }

    @Test("closing the estate while the fact pass waits on a per-fact encode drops it: no row written after")
    func closeDuringThePerFactEncodeDropsIt() async throws {
        let (kit, handle, store) = try await provision()
        _ = try await kit.reindexMissing(handle: handle, now: Self.now, retrainTail: false)
        try await file(kit, handle, "fact-closed-per-fact")
        let gate = Gate()
        await kit.registerSpanEncoder(BatchFailsThenGatedEncoder(gate: gate), for: handle)

        _ = try await kit.reindexMissingDeferred(handle: handle, now: Self.now)
        let pass = try #require(await kit.factVectorPassTask(for: handle))
        // The batch call failed at once; the pass is now held inside the
        // fact's own encode.
        await gate.arrived()

        try await kit.close(handle)
        #expect(await kit.factVectorPassTask(for: handle) == nil, "close drops the pass")

        await gate.open()
        await pass.value

        // The guard: `encodeFactVectors` checks `Task.isCancelled` after the
        // fact's vectors are in hand and before `store.writeSpanVectors`.
        // With the check only at the top of the loop, the per-fact encode
        // returns after the close and the pass writes this fact's rows.
        #expect(try await rows(store, "fact-closed-per-fact").isEmpty,
                "the cancelled pass writes nothing after its per-fact encode returns")
        #expect(await kit.derivedRebuildActive(for: handle) == false,
                "the finished pass touches no span of the closed estate")
    }

    @Test("the deferred import tail pays owed facts on its no-Corpus exit")
    func deferredImportTailPaysFactsWithoutACorpus() async throws {
        // A LocusOnly estate has no Corpus. It is given a vector store (the
        // span store of a GLK estate in the same kit, which the fact pass
        // writes by fact id) so the fact pass has somewhere to write: the
        // fact pass needs the vector store and the encoder, not the Corpus.
        let (kit, glkHandle, store) = try await provision()
        defer { Task { try? await kit.close(glkHandle) } }
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let handle = try await kit.provision(
            newDatabase: try await newEstateDatabase(storage),
            storage: storage, owner: OwnerCredentials(ownerIdentifier: "owner-fact-vectors-locus"),
            params: EstateProvisionParams(
                estateName: "Fact Vector No-Corpus Estate", kind: .locusOnly,
                zoomWindowLow: 1, zoomWindowHigh: 10,
                frameworkProfile: "KnowledgeWork", syncMode: .none),
            embeddingModels: [.deterministic], now: Self.now)
        defer { Task { try? await kit.close(handle) } }
        #expect(await kit.corpusKits[handle] == nil, "precondition: no Corpus")
        await kit.registerVectorStore(store, for: handle)
        try await file(kit, handle, "fact-no-corpus")
        // The gate holds the detached pass inside its encode, so its task is
        // still registered when it is looked up below. Without it the pass can
        // finish and drop its entry first, and the lookup races it.
        let gate = Gate()
        await kit.registerSpanEncoder(GatedEncoder(gate: gate), for: handle)

        let pending = try await kit.reindexMissingDeferred(handle: handle, now: Self.now)
        #expect(pending == 0)

        // The guard: were the no-Corpus exit to return without starting the
        // fact pass, there would be no task here and no rows below.
        let pass = try #require(await kit.factVectorPassTask(for: handle),
                                "the no-Corpus exit starts the fact pass")
        await gate.open()
        await pass.value
        #expect(try await rows(store, "fact-no-corpus").count == 2)
        let estate = try await kit.estate(for: handle)
        #expect(try await estate.countFactVectorDebt() == 0)
    }
}
