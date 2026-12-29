// RetrainSpanTests.swift
//
// The basis retrain is visible (GLK-RETRAIN-VISIBLE-01), twin of Rust
// `retrain_span_parity.rs`: `reindexCorpus` opens the derived-rebuild span
// for its length and closes it on every exit path, records each progress
// report for `moot_rebuild_status`, hands the report to the host's observer,
// and drops the report when the span closes. A span is closed with the token
// its open returned, so a close from a run that outlived an estate close
// leaves the reopened estate's span open.

import Testing
import Foundation
import LocusKit
import CorpusKit
import PersistenceKit
import PersistenceKitInMemory
import GeniusLocusKitTestSupport
@testable import GeniusLocusKit

@Suite("Basis retrain span and progress")
struct RetrainSpanTests {
    private static let captureNow = Date(timeIntervalSince1970: 1_709_618_828)

    private func provisionGLKEstate() async throws -> (GeniusLocusKit, EstateHandle) {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "owner-retrain-span-tests")
        let config = EstateConfiguration(estateID: UUID(), backend: .inMemory)
        let storage = InMemoryStorage(configuration: config)
        let params = EstateProvisionParams(
            estateName: "Retrain Span Test Estate",
            kind: .glk,
            zoomWindowLow: 1,
            zoomWindowHigh: 10,
            frameworkProfile: "KnowledgeWork",
            syncMode: .none,
            lifetime: .ephemeral
        )
        let handle = try await kit.provision(
            newDatabase: try await newEstateDatabase(storage),
            storage: storage, owner: owner, params: params,
            embeddingModels: [.deterministic], now: fixedReferenceTime)
        return (kit, handle)
    }

    private func captureFrame(_ content: String) -> CaptureFrame {
        CaptureFrame(
            content: content,
            channel: .typed,
            room: "retrain-span-tests",
            latticeAnchor: .udc("000"),
            addedBy: "retrain-span-tests",
            embeddingModelID: "test-model-v1"
        )
    }

    /// Collects the observer's reports across the retrain's executor hops.
    private final class Reports: @unchecked Sendable {
        private let lock = NSLock()
        private var items: [RebuildProgress] = []
        func append(_ p: RebuildProgress) { lock.lock(); items.append(p); lock.unlock() }
        var all: [RebuildProgress] { lock.lock(); defer { lock.unlock() }; return items }
    }

    @Test("reindexCorpus opens the span, reports progress and closes it")
    func retrainOpensReportsCloses() async throws {
        let (kit, handle) = try await provisionGLKEstate()
        let frames = (0..<12).map {
            captureFrame("Retrain span note \($0): the basis is learned from every document.")
        }
        _ = try await kit.captureBatch(handle, frames, now: Self.captureNow)

        let reports = Reports()
        await kit.setRebuildProgressObserver(handle) { reports.append($0) }

        #expect(await kit.derivedRebuildActive(for: handle) == false)
        #expect(await kit.derivedRebuildProgress(for: handle) == nil)

        let completed = try await kit.reindexCorpus(handle: handle, now: Date(timeIntervalSince1970: 1_750_000_000))
        #expect(completed)

        #expect(await kit.derivedRebuildActive(for: handle) == false)
        #expect(await kit.derivedRebuildProgress(for: handle) == nil)
        let seen = reports.all
        #expect(!seen.isEmpty)
        #expect(seen.first?.phase == .training)
        // A deterministic model has no trainable basis, so there is no publish
        // report: the last report is the re-embed tail at done == total. With a
        // trainable model the last report is `.publishing` (CorpusKit's own test).
        #expect(seen.last?.phase == .reEmbedding || seen.last?.phase == .publishing)
        // Every report carries the same document total, the corpus's own
        // count (the estate may index more than the captured drawers).
        let totals = Set(seen.map(\.total))
        #expect(totals.count == 1 && (totals.first ?? 0) >= 12, "totals: \(totals)")
        #expect(seen.last?.done == seen.last?.total)
        #expect(zip(seen, seen.dropFirst()).allSatisfy { $0.done <= $1.done })
    }

    @Test("the transport decides whether an import tail queues the retrain")
    func transportDecidesTheRequest() async throws {
        let (kit, handle) = try await provisionGLKEstate()
        #expect(await kit.serveTransport(for: handle) == .stdio)
        #expect(await kit.requestRetrainIfResident(handle, now: Date()) == false, "a stdio serve queues nothing")
        await kit.setServeTransport(handle, .resident)
        #expect(await kit.requestRetrainIfResident(handle, now: Date()), "the resident queues the retrain-basis duty")
    }

    @Test("span depth nests and the report survives until the last close")
    func spanDepthAndProgress() async throws {
        let (kit, handle) = try await provisionGLKEstate()
        let outer = await kit.openDerivedRebuildSpan(handle)
        let inner = await kit.openDerivedRebuildSpan(handle)
        await kit.recordRebuildProgress(handle, RebuildProgress(phase: .reEmbedding, modelID: "lsa-v1", done: 500, total: 1_000))
        #expect(await kit.derivedRebuildActive(for: handle))
        await kit.closeDerivedRebuildSpan(handle, inner)
        #expect(await kit.derivedRebuildActive(for: handle))
        #expect(await kit.derivedRebuildProgress(for: handle)?.done == 500)
        await kit.closeDerivedRebuildSpan(handle, outer)
        #expect(await kit.derivedRebuildActive(for: handle) == false)
        #expect(await kit.derivedRebuildProgress(for: handle) == nil)
        await kit.setRebuildProgressObserver(handle, nil)
        await kit.recordRebuildProgress(handle, RebuildProgress(phase: .training, modelID: "", done: 0, total: 0))
    }

    @Test("closing a span twice leaves depth 0, and a later open is reported")
    func spanCloseWithNoneOpenSaturates() async throws {
        let (kit, handle) = try await provisionGLKEstate()
        // A token closed twice closes a span the estate no longer holds: the
        // depth stays at 0 (no entry) rather than going to -1, which would
        // hide the next open.
        let span = await kit.openDerivedRebuildSpan(handle)
        await kit.closeDerivedRebuildSpan(handle, span)
        await kit.closeDerivedRebuildSpan(handle, span)
        #expect(await kit.derivedRebuildDepth[handle] == nil, "depth 0 after a close with no open span")
        #expect(await kit.derivedRebuildActive(for: handle) == false)
        let later = await kit.openDerivedRebuildSpan(handle)
        #expect(await kit.derivedRebuildActive(for: handle), "a later open is reported")
        await kit.closeDerivedRebuildSpan(handle, later)
        #expect(await kit.derivedRebuildActive(for: handle) == false)
    }

    @Test("a span close from before an estate close leaves the reopened estate's span open")
    func staleSpanCloseAfterReopenIsIgnored() async throws {
        // The estate is opened over a storage the test keeps, so the same
        // estate reopens into the same kit with an equal handle.
        let kit = GeniusLocusKit()
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let owner = OwnerCredentials(ownerIdentifier: "owner-retrain-span-stale")
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: Self.captureNow)
        let handle = try await kit.open(
            storage: storage, owner: owner, identityKeyStore: InMemoryEstateIdentityKeyStore(),
            now: Self.captureNow)
        // A background run (the drawer backfill of `reindexMissingDeferred`)
        // opens its span, and the estate closes while it runs.
        let stale = await kit.openDerivedRebuildSpan(handle)
        try await kit.close(handle)

        let reopened = try await kit.open(
            storage: storage, owner: owner, identityKeyStore: InMemoryEstateIdentityKeyStore(),
            now: Self.captureNow)
        #expect(reopened == handle, "precondition: handles are equal across reopens")
        let current = await kit.openDerivedRebuildSpan(reopened)
        #expect(current != stale, "precondition: the reopened estate's span carries a new generation")

        // The stale run finishes and closes its span.
        await kit.closeDerivedRebuildSpan(reopened, stale)

        // The guard: `closeDerivedRebuildSpan` ignores a token whose
        // generation is not the estate's (`derivedRebuildGenerations[handle]
        // == token.generation`), and `close` drops the generation. Without
        // either, the stale close takes the new span's count and the
        // reopened estate reads idle while its own run is still going.
        #expect(await kit.derivedRebuildActive(for: reopened),
                "the new span is still active after the stale close")
        await kit.closeDerivedRebuildSpan(reopened, current)
        #expect(await kit.derivedRebuildActive(for: reopened) == false)
        try await kit.close(reopened)
    }

    @Test("a span opened on a closed handle cannot close the reopened estate's span")
    func spanOpenedOnAClosedHandleCannotCloseTheReopenedSpan() async throws {
        let kit = GeniusLocusKit()
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let owner = OwnerCredentials(ownerIdentifier: "owner-retrain-span-closed-open")
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: Self.captureNow)
        let handle = try await kit.open(
            storage: storage, owner: owner, identityKeyStore: InMemoryEstateIdentityKeyStore(),
            now: Self.captureNow)
        try await kit.close(handle)

        // A run that reached its span after the close (the no-Corpus exit of
        // `reindexMissingDeferred`) opens a span on the closed handle.
        let stale = await kit.openDerivedRebuildSpan(handle)
        #expect(await kit.derivedRebuildActive(for: handle) == false,
                "no span opens on a handle that is not open")

        let reopened = try await kit.open(
            storage: storage, owner: owner, identityKeyStore: InMemoryEstateIdentityKeyStore(),
            now: Self.captureNow)
        #expect(reopened == handle, "precondition: handles are equal across reopens")
        let current = await kit.openDerivedRebuildSpan(reopened)

        // The stale run finishes and closes its span.
        await kit.closeDerivedRebuildSpan(reopened, stale)

        // The guard: `open` assigns a fresh generation and
        // `openDerivedRebuildSpan` on a handle that is not open returns
        // generation 0, which no open assigns. Were the closed-handle open to
        // create the generation and `open` keep it, the reopened estate's
        // span would carry the stale token's generation and this close would
        // take its count.
        #expect(await kit.derivedRebuildActive(for: reopened),
                "the new span is still active after the stale close")
        await kit.closeDerivedRebuildSpan(reopened, current)
        #expect(await kit.derivedRebuildActive(for: reopened) == false)
        try await kit.close(reopened)
    }
}
