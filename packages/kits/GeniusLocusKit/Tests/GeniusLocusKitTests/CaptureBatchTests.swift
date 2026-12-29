// CaptureBatchTests.swift
//
// GLK_BATCH1 — acceptance tests for `captureBatch(_:_:now:)`.
//
// Verifies:
//   - Empty frames slice is a no-op returning an empty array
//   - A batch of N frames inserts all N drawers and returns them
//   - Each returned drawer has a distinct non-empty ID
//   - All batch-inserted drawers are recall-visible
//   - Content round-trips through a single-frame batch
//   - An unknown handle throws estateNotOpen
//   - A supersede refused inside a batch surfaces as VerbError.disciplineViolation
//     (R-205), the typed case single capture already returns
//   - A refused batch writes no drawer and no audit event
//   - The wing-lexicon fold persists the caller's `now`, not a frame's
//     `captureDate`
//
// The refusal cases are in CaptureBatchTests+Refusal.swift, the caller-instant
// cases in CaptureBatchTests+CallerInstant.swift, and classify parity in
// CaptureBatchTests+ClassifyParity.swift.
//
// Transaction semantics: the in-memory backend's transaction restores a
// rollback snapshot when the block throws, so a refused batch leaves no
// drawer or audit row behind, including rows inserted before the refusal.
// The SQLite-backed rollback contract is owned by TransactionBoundaryTests
// (PersistenceKit).

import Testing
import Foundation
import CorpusKit
import CorpusKitProviders
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import SubstrateTypes
@testable import GeniusLocusKit
import GeniusLocusKitTestSupport

@Suite("CaptureBatchTests — bulk import via single-transaction batch", .scratchDirectory)
struct CaptureBatchTests {

    static let writeInstant = Date(timeIntervalSince1970: 1_800_000_000)

    // MARK: - Helpers

    /// Open a minimal LocusKit-only estate — no Corpus or VectorStore needed.
    func openEstate() async throws -> (GeniusLocusKit, EstateHandle) {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "capture-batch-tests")
        let config = EstateConfiguration(estateID: UUID(), backend: .inMemory)
        let storage = InMemoryStorage(configuration: config)
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: fixedReferenceTime)
        let handle = try await kit.open(storage: storage, owner: owner, now: fixedReferenceTime)
        return (kit, handle)
    }

    func captureFrame(_ content: String) -> CaptureFrame {
        CaptureFrame(
            content: content,
            channel: .typed,
            room: "capture-batch-tests",
            latticeAnchor: .udc("000"),
            addedBy: "capture-batch-tests",
            embeddingModelID: "test-model-v1"
        )
    }

    private func recallAll() -> RecallFrame {
        RecallFrame(
            filterChain: [.unconfirmed],
            hydrationLevel: .structured,
            ordering: .byEventTimeDesc
        )
    }

    // MARK: - Tests

    /// An empty frames array is a no-op that returns an empty array.
    @Test
    func emptyBatchIsNoOp() async throws {
        let (kit, handle) = try await openEstate()
        defer { Task { try? await kit.close(handle) } }

        let result = try await kit.captureBatch(handle, [], now: Self.writeInstant)
        #expect(result.isEmpty, "empty input must produce empty output")
    }

    /// Three frames → three drawers returned; each has a distinct non-empty ID.
    @Test
    func batchInsertReturnsAllDrawers() async throws {
        let (kit, handle) = try await openEstate()
        defer { Task { try? await kit.close(handle) } }

        let frames = [
            captureFrame("first drawer content"),
            captureFrame("second drawer content"),
            captureFrame("third drawer content"),
        ]
        let drawers = try await kit.captureBatch(handle, frames, now: Self.writeInstant)
        #expect(drawers.count == 3, "must return one drawer per input frame")
        let ids = Set(drawers.map(\.id))
        #expect(ids.count == 3, "all returned drawer IDs must be distinct")
        for d in drawers {
            #expect(!d.id.isEmpty, "drawer ID must be non-empty")
        }
    }

    /// Drawers inserted via `captureBatch` are recall-visible.
    @Test
    func batchInsertedDrawersAreRecallVisible() async throws {
        let (kit, handle) = try await openEstate()
        defer { Task { try? await kit.close(handle) } }

        let frames = [captureFrame("recall visible alpha"), captureFrame("recall visible beta")]
        let inserted = try await kit.captureBatch(handle, frames, now: Self.writeInstant)
        let insertedIDs = Set(inserted.map(\.id))

        let recalled = try await kit.recall(handle, recallAll(), now: Self.writeInstant)
        let recalledIDs = Set(recalled.map(\.id))
        for id in insertedIDs {
            #expect(recalledIDs.contains(id),
                    "captureBatch drawer \(id) must appear in recall")
        }
    }

    /// Content round-trips through a single-frame batch.
    @Test
    func singleFrameBatchRoundTripsContent() async throws {
        let (kit, handle) = try await openEstate()
        defer { Task { try? await kit.close(handle) } }

        let content = "the quick brown fox"
        let drawers = try await kit.captureBatch(handle, [captureFrame(content)], now: Self.writeInstant)
        #expect(drawers.count == 1)
        #expect(drawers[0].content == content)
    }

    /// Batch capture classifies sentinel UDC frames before storage so federation
    /// latticeSubtree scopes evaluate against the real category.
    @Test
    func batchCaptureClassifiesSentinelAnchorsBeforeStorage() async throws {
        let (kit, handle) = try await openEstate()
        defer { Task { try? await kit.close(handle) } }

        let drawers = try await kit.captureBatch(handle, [
            captureFrame("software engineering algorithms data structures")
        ], now: Self.writeInstant)

        #expect(drawers.count == 1)
        #expect(drawers[0].udcCode == "004",
                "classifiable batch content must not remain under the unclassified sentinel")
    }

    @Test("code kind reaches FDC 005 through single and batch capture")
    func codeKindClassifiesThroughEveryCapturePath() async throws {
        let (kit, handle) = try await openEstate()
        defer { Task { try? await kit.close(handle) } }

        var shortCode = captureFrame("x += 1")
        shortCode.kind = .code
        shortCode.latticeAnchor = LatticeAnchor(
            udcCode: "000", udcFacets: "004", wikidataQidsSecondary: "Q1")
        let single = try await kit.capture(handle, shortCode, mode: .regular, now: Self.writeInstant)
        #expect(single.udcCode == "005")
        #expect(single.wikidataQID == nil)
        #expect(single.udcFacets == "004")
        #expect(single.wikidataQidsSecondary == "Q1")

        var swiftCode = captureFrame(
            "import Foundation\npublic struct User { public let name: String }")
        swiftCode.kind = .code
        let batch = try await kit.captureBatch(handle, [swiftCode], now: Self.writeInstant.addingTimeInterval(1))
        #expect(batch[0].udcCode == "005")
        #expect(batch[0].wikidataQID == "Q17118377")
    }

    /// A closed (stale) handle throws `GeniusLocusKitError.estateNotOpen`.
    @Test
    func closedHandleThrowsEstateNotOpen() async throws {
        let (kit, handle) = try await openEstate()
        try await kit.close(handle)
        // handle is now stale — captureBatch must throw estateNotOpen.
        var threw = false
        do {
            _ = try await kit.captureBatch(handle, [captureFrame("test")], now: Self.writeInstant)
        } catch GeniusLocusKitError.estateNotOpen {
            threw = true
        }
        #expect(threw, "closed handle must throw estateNotOpen")
    }
}
