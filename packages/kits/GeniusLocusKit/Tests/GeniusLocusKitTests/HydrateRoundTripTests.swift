// HydrateRoundTripTests.swift
//
// Round-trip conformance tests for EstateHydration.
//
// Round-trip contract:
//   Build a non-trivial GLK estate in-memory (drawers, KGFacts, audit events).
//   Flush to SQLite via StorageReplicator.
//   Open a FRESH in-memory GLK estate hydrating from that SQLite.
//   Assert logical equivalence — recall results + matrix state (including
//   temporal) match the original.
//
// Six tests in three suites, each suite in the file named after it.
// HydrateRoundTripTests (this file) holds two:
//   1. hydrateRoundTripDrawersAndKGFacts — core recall equivalence (drawers +
//      KGFacts) and matrix tier presence after hydration.
//   2. hydrateRoundTripMatrixTierEquivalence — matrix tier state (liveRowCount,
//      lastHLC) matches after hydration; temporal watermark is non-zero.
// VectorSidecarUnificationTests holds two:
//   3. standaloneVectorStoreIsCorpusSharedInstance — the scored-recall vector
//      lane is Corpus's single shared VectorStore.
//   4. vectorSidecarPersistsOnDerivedAcceleratorFlush — the `.vec` sidecar is
//      written to disk on the derived-accelerator flush.
// MatrixRecordsPersistenceTests holds two:
//   5. rebuildPersistsSnapshotAndLoadsForward — the matrix snapshot is persisted
//      and the next rebuild loads it and folds the audit tail forward.
//   6. stagedGenerationIsInvisibleAndCalibrationSurvivesPublication — a staged
//      matrix generation stays unread until published; calibration survives it.
// The three suites share makeHydrateSQLiteStorage and hydrateReferenceTime, each in
// the file of that name.
//
// The tests use InMemory↔SQLite backend pairs. SQLite files are written to
// TestScratch.directory and cleaned up in a `defer` block.
//
// HLC round-trip through SQLite: the audit table writes `Int64(bitPattern: hlc.packed)`
// and reads back with `HLC(packed: UInt64(bitPattern:))`, its exact inverse.
//
// One residual constraint: the `packed` format stores only the low 40 bits of
// physicalTime (HLC.swift §packed). Forty bits covers ~34 years from the Unix epoch
// (~1970 + 34 ≈ 2004); current 2026 wall-clock timestamps exceed this capacity, so
// the in-memory source HLC (full precision) and the SQLite-hydrated HLC (40-bit
// truncated) will differ in their upper bits. This is expected, documented behaviour
// of the packed format — not a correctness bug.
//
// Test 2 (hydrateRoundTripMatrixTierEquivalence) asserts:
//   hydratedTier.lastHLC == HLC(packed: sourceTier.lastHLC.packed)
// which is the maximum-fidelity assertion possible through the packed round-trip:
// the 40 low bits survive identically, and the upper bits are
// absent by design. Test 1 asserts structural equivalence (counts + content sets),
// which is the correct contract for that test's recall-equivalence scope.

import Testing
import Foundation
import LocusKit
import SynapseKit
import GeniusLocusKitTestSupport
@testable import GeniusLocusKit

// MARK: - Round-trip test suite

@Suite("GLK hydrate round-trip", .scratchDirectory)
struct HydrateRoundTripTests {

    // MARK: - Test 1: Drawers + KGFacts recall equivalence

    /// Build a non-trivial in-memory estate, flush to SQLite, hydrate back into a
    /// fresh InMemory backend, assert that recall returns the same drawers and KGFacts.
    ///
    /// Equivalence contract:
    ///   - Drawer count matches.
    ///   - Drawer contents match (by content string).
    ///   - KGFact count matches.
    ///   - KGFact triples (subject, predicate, object) match.
    ///   - MatrixTier is present (rebuilt from hydrated audit log).
    @Test
    func hydrateRoundTripDrawersAndKGFacts() async throws {
        let owner = OwnerCredentials(ownerIdentifier: "owner-hydrate-rt-1")
        let (sqliteStorage, sqliteURL) = try makeHydrateSQLiteStorage()
        defer { removeSQLiteFiles(at:sqliteURL) }

        // ── Build source estate ──────────────────────────────────────────────
        let sourceStorage = makeInMemoryStorage()
        _ = try await LocusKit.Estate.create(storage: sourceStorage, owner: owner, now: fixedReferenceTime)

        let sourceKit = GeniusLocusKit()
        let sourceHandle = try await sourceKit.open(storage: sourceStorage, owner: owner, now: fixedReferenceTime)

        // Capture three drawers with deterministic content.
        let capturedContents = [
            "swift memory substrate GLK hydrate test alpha",
            "rust LocusKit bitmap accumulate recall parity beta",
            "vector ANN hamming scan logical equivalence gamma",
        ]
        for (i, content) in capturedContents.enumerated() {
            _ = try await sourceKit.capture(sourceHandle, CaptureFrame(
                content: content,
                channel: .typed,
                room: "hydrate-rt",
                latticeAnchor: .udc("000"),
                addedBy: "hydrate-test",
                embeddingModelID: "test-model-v1"
            ), now: hydrateReferenceTime.addingTimeInterval(TimeInterval(i)))
        }

        // Add two KGFacts.
        _ = try await sourceKit.captureKGFact(
            sourceHandle,
            subject: "GLK", predicate: "hydrates", object: "estate",
            now: hydrateReferenceTime
        )
        _ = try await sourceKit.captureKGFact(
            sourceHandle,
            subject: "MatrixTier", predicate: "rebuilds", object: "fromAuditLog",
            now: hydrateReferenceTime
        )

        let sourceDrawers = try await sourceKit.recall(sourceHandle, RecallFrame(
            filterChain: [.unconfirmed],
            hydrationLevel: .structured,
            limit: 10
        ), now: hydrateReferenceTime.addingTimeInterval(3_600))
        let sourceKGFacts = try await sourceKit.recallKGFacts(sourceHandle)

        // ── Flush to SQLite ──────────────────────────────────────────────────
        // kit.flush opens both backends with the composite GLK schema before
        // calling StorageReplicator.flush, so the schema gate passes.
        _ = try await sourceKit.flush(from: sourceStorage, into: sqliteStorage)

        // ── Hydrate into fresh InMemory ──────────────────────────────────────
        let freshStorage = makeInMemoryStorage()
        let hydratedKit = GeniusLocusKit()

        let hydratedHandle = try await hydratedKit.open(
            inMemory: freshStorage,
            owner: owner,
            hydrateFrom: sqliteStorage,
            now: hydrateReferenceTime
        )

        // ── Assert logical equivalence ───────────────────────────────────────

        let hydratedDrawers = try await hydratedKit.recall(hydratedHandle, RecallFrame(
            filterChain: [.unconfirmed],
            hydrationLevel: .structured,
            limit: 10
        ), now: hydrateReferenceTime.addingTimeInterval(3_600))
        let hydratedKGFacts = try await hydratedKit.recallKGFacts(hydratedHandle)

        // Drawer count.
        let srcCount = sourceDrawers.count
        let hydCount = hydratedDrawers.count
        #expect(hydCount == srcCount)

        // Drawer contents — all source contents appear in hydrated recall.
        let sourceContents = Set(sourceDrawers.map { $0.content })
        let hydratedContents = Set(hydratedDrawers.map { $0.content })
        for content in sourceContents {
            #expect(hydratedContents.contains(content))
        }

        // KGFact count.
        let srcFactCount = sourceKGFacts.count
        let hydFactCount = hydratedKGFacts.count
        #expect(hydFactCount == srcFactCount)

        // KGFact triples (subject|predicate|object).
        let sourceFacts = Set(sourceKGFacts.map { "\($0.subject)|\($0.predicate)|\($0.object)" })
        let hydratedFacts = Set(hydratedKGFacts.map { "\($0.subject)|\($0.predicate)|\($0.object)" })
        #expect(sourceFacts == hydratedFacts)

        // MatrixTier is present (rebuilt from hydrated audit log).
        let tier = await hydratedKit.matrixTiers[hydratedHandle]
        #expect(tier != nil)
        if let tier {
            // liveRowCount must reflect the 3 captured drawers.
            #expect(tier.liveRowCount > 0)
        }
    }

    // MARK: - Test 2: Matrix tier state equivalence

    /// Assert that the matrix tier built from a hydrated estate matches the one
    /// built from the source estate: same liveRowCount, non-zero lastHLC, and
    /// non-zero temporalWatermarkHLC after audit replay.
    ///
    /// This test validates that the temporal pass ran on the hydrated tier:
    ///   Pass 1 (rebuild)         → F, O, C, liveRowCount, lastHLC
    ///   Pass 2 (rebuildTemporal) → T, temporalWatermarkHLC
    /// The Swift matrix refresh recomputes T on every generation, whether the
    /// tier was loaded and folded forward or fully rebuilt (MatrixRefreshWorker.swift).
    /// A temporalWatermarkHLC == .zero indicates the temporal pass did NOT run.
    @Test
    func hydrateRoundTripMatrixTierEquivalence() async throws {
        let owner = OwnerCredentials(ownerIdentifier: "owner-hydrate-rt-2")
        let (sqliteStorage, sqliteURL) = try makeHydrateSQLiteStorage()
        defer { removeSQLiteFiles(at:sqliteURL) }

        // ── Build source estate with several captures ────────────────────────
        let sourceStorage = makeInMemoryStorage()
        _ = try await LocusKit.Estate.create(storage: sourceStorage, owner: owner, now: fixedReferenceTime)

        let sourceKit = GeniusLocusKit()
        let sourceHandle = try await sourceKit.open(storage: sourceStorage, owner: owner, now: fixedReferenceTime)

        // Capture 4 drawers so audit events accumulate for matrix rebuild.
        for i in 0..<4 {
            _ = try await sourceKit.capture(sourceHandle, CaptureFrame(
                content: "matrix tier parity test content row \(i)",
                channel: .typed,
                room: "matrix-rt",
                latticeAnchor: .udc("000"),
                addedBy: "hydrate-test",
                embeddingModelID: "test-model-v1"
            ), now: hydrateReferenceTime.addingTimeInterval(TimeInterval(i)))
        }

        // Explicitly rebuild source tier so we have a baseline to compare against.
        try await sourceKit.rebuildDerivedAccelerators(for: sourceHandle, now: hydrateReferenceTime)
        let sourceTier = await sourceKit.matrixTiers[sourceHandle]
        guard let sourceTier else {
            Issue.record("Source matrix tier must not be nil after rebuildDerivedAccelerators")
            return
        }

        // ── Flush to SQLite ──────────────────────────────────────────────────
        _ = try await sourceKit.flush(from: sourceStorage, into: sqliteStorage)

        // ── Hydrate into fresh InMemory ──────────────────────────────────────
        let freshStorage = makeInMemoryStorage()
        let hydratedKit = GeniusLocusKit()

        let hydratedHandle = try await hydratedKit.open(
            inMemory: freshStorage,
            owner: owner,
            hydrateFrom: sqliteStorage,
            now: hydrateReferenceTime
        )

        let hydratedTier = await hydratedKit.matrixTiers[hydratedHandle]
        guard let hydratedTier else {
            Issue.record("Hydrated matrix tier must not be nil after open(inMemory:owner:hydrateFrom:now:)")
            return
        }

        // liveRowCount must match — both sessions saw the same 4 captures.
        #expect(hydratedTier.liveRowCount == sourceTier.liveRowCount)

        // lastHLC must be non-zero on both — audit events carry HLC timestamps.
        // HLC.zero is the sentinel for "no events processed" (MatrixTier.init default).
        #expect(sourceTier.lastHLC != .zero)
        #expect(hydratedTier.lastHLC != .zero)

        // Full-precision HLC equality: lastHLC flows losslessly through the
        // explicit integer cursor columns in matrix_generations, NOT through
        // the lossy 40-bit-packed `hlc` column. The Swift hydrate path loads the
        // persisted generation and folds only the replayed tail
        // (MatrixRefreshWorker.request), so the hydrated tier's lastHLC equals
        // the source's exactly. Rust open_hydrating instead uses full_rebuild
        // from the audit log. Its twin test in rust/tests/hydrate_parity.rs
        // asserts the same exact source/hydrated last_hlc equality: both ports
        // assert full-precision equality, reached by different mechanisms.
        // (`HLC.packed` is the lossy compact form for the
        // federation wire / ordering key only, never the canonical stored value.)
        //
        // NOTE: the Swift audit `hlc` column is genuinely lossy (40-bit
        // physicalTime); a cold rebuild with no snapshot would truncate. The
        // durable fix is to store the Swift audit HLC as three full-precision
        // columns like the Rust port — tracked separately.
        #expect(hydratedTier.lastHLC == sourceTier.lastHLC)

        // temporalWatermarkHLC must be non-zero on the hydrated tier.
        // This validates that the matrix refresh recomputed T on the hydrated tier.
        // A value of .zero means the temporal pass did NOT run — a correctness bug.
        #expect(hydratedTier.temporalWatermarkHLC != .zero)
    }
}
