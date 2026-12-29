import Testing
import SubstrateTypes
import Foundation
@testable import LocusKit
// DO NOT REIMPLEMENT SUBSTRATE MATH: the primitives are conformance-gated across ports,
// so a local copy drifts. See packages/libs/Substrate{Types,Kernel,ML}/AGENTS.md.
import SubstrateLib

extension EvaluatorTests {

    // MARK: - Bitmap-tier filters

    @Test(".currentlyBelieve excludes superseded drawer (state=3)")
    func currentlyBelieve_excludesSuperseded() async throws {
        let estate = try await makeEstate()
        let lineage = UUID()
        let d1 = try await captureAndConfirm(
            frame(content: "v1", lineage: lineage), into: estate
        )
        // Capture v2 with the same lineageID — supersession cascade
        // flips d1 to state=.superseded per § 6.2.
        let f2 = frame(content: "v2", lineage: lineage)
        let d2Raw = try await estate.capture(f2, now: d1.filedAt.addingTimeInterval(1))
        try await estate._setProvenance(rowID: d2Raw.id, newProvenance: 0x40000)
        let stream = await estate.recall(
            RecallFrame(filterChain: [.currentlyBelieve, .userConfirmed]),
            now: TestInstant.now
        )
        let rows = await drain(stream)
        #expect(rows.count == 1)
        #expect(rows.first?.id == d2Raw.id)
        #expect(rows.first?.id != d1.id)
    }

    @Test(".trustworthy excludes drawer with trust=.derived (above threshold)")
    func trustworthy_excludesDerived() async throws {
        let estate = try await makeEstate()
        let d = try await captureAndConfirm(frame(), into: estate)
        // Set trust to .derived (rawValue=4) at bits 18–23: 4 << 18 = 0x100000.
        // OR over the existing adjective bits so state/sensitivity bits
        // stay at their defaults (zero).
        try await estate._setAdjective(rowID: d.id, newAdjective: 0x100000)
        let stream = await estate.recall(
            RecallFrame(filterChain: [.currentlyBelieve, .trustworthy, .userConfirmed]),
            now: TestInstant.now
        )
        let rows = await drain(stream)
        #expect(rows.isEmpty)
    }

    @Test(".requiresConfirmation includes drawer with trust=.derived")
    func requiresConfirmation_includesDerived() async throws {
        let estate = try await makeEstate()
        let d = try await captureAndConfirm(frame(), into: estate)
        try await estate._setAdjective(rowID: d.id, newAdjective: 0x100000)
        let stream = await estate.recall(
            RecallFrame(filterChain: [
                .currentlyBelieve, .requiresConfirmation, .userConfirmed
            ]),
            now: TestInstant.now
        )
        let rows = await drain(stream)
        #expect(rows.count == 1)
    }

    @Test("Tier boundary: elevated included in DEFAULT recall; restricted excluded")
    func tierBoundary_defaultCeiling_elevatedIncluded_restrictedExcluded() async throws {
        // Per data-movement privacy tiers / VK-TIER-01: the Normal-tier ceiling is
        // `.elevated`. `restricted` is Private tier and must be absent from
        // default (no-claims) recall.
        let estate = try await makeEstate()
        let dElevated = try await captureAndConfirm(
            frame(content: "elevated-row", sensitivity: .elevated), into: estate
        )
        let dRestricted = try await captureAndConfirm(
            frame(content: "restricted-row", sensitivity: .restricted), into: estate
        )
        // Unconstrained recall — default ceiling is `.elevated`.
        let stream = await estate.recall(RecallFrame(filterChain: []), now: TestInstant.now)
        let rows = await drain(stream)
        #expect(rows.contains(where: { $0.id == dElevated.id }),
            "elevated drawer must appear in default (no-claims) recall after tier alignment")
        #expect(!rows.contains(where: { $0.id == dRestricted.id }),
            "restricted drawer must be absent from default recall (Private tier)")
    }

    @Test("Sensitivity-withheld result reports only default-ceiling exclusions")
    func sensitivityWithheldResult_countsOnlyDefaultCeilingExclusions() async throws {
        let path = TestScratch.directory
            .appendingPathComponent("locuskit-withheld-\(UUID().uuidString).sqlite3")
        defer { try? FileManager.default.removeItem(at: path) }
        let filedAt = Date(timeIntervalSince1970: 1_700_000_000)
        let store = try await DrawerStore(storage: TestStorage.sqlite(path), now: filedAt)
        let drawers = [
            Drawer(id: "normal", content: "normal", parentNodeId: "test-parent",
                   addedBy: "test-agent", filedAt: filedAt, embeddingModelID: "test-v1",
                   provenance: 0x40000),
            Drawer(id: "elevated", content: "elevated", parentNodeId: "test-parent",
                   addedBy: "test-agent", filedAt: filedAt, embeddingModelID: "test-v1",
                   provenance: 0x40000,
                   adjectiveBitmap: Int64(AdjectiveSensitivity.elevated.rawValue) << 6),
            Drawer(id: "restricted", content: "restricted", parentNodeId: "test-parent",
                   addedBy: "test-agent", filedAt: filedAt, embeddingModelID: "test-v1",
                   provenance: 0x40000,
                   adjectiveBitmap: Int64(AdjectiveSensitivity.restricted.rawValue) << 6),
        ]

        let normalFrame = try await BitmapEvaluator.evaluateResult(
            frame: RecallFrame(filterChain: []), drawers: drawers, store: store
        )
        #expect(normalFrame.rows.count == 2)
        #expect(normalFrame.withheldBySensitivity == 1)

        let elevatedFrame = try await BitmapEvaluator.evaluateResult(
            frame: RecallFrame(filterChain: [.sensitivityAtMost(.secret)]),
            drawers: drawers,
            store: store
        )
        #expect(elevatedFrame.rows.count == 3)
        #expect(elevatedFrame.withheldBySensitivity == 0)

        let explicitSensitivityFrame = try await BitmapEvaluator.evaluateResult(
            frame: RecallFrame(filterChain: [.sensitivity(.restricted)]),
            drawers: drawers,
            store: store
        )
        #expect(explicitSensitivityFrame.withheldBySensitivity == 0)
    }

    @Test(".sensitivityAtMost(.elevated) includes elevated drawer")
    func sensitivityAtMost_includesElevated() async throws {
        let estate = try await makeEstate()
        _ = try await captureAndConfirm(
            frame(sensitivity: .elevated), into: estate
        )
        let stream = await estate.recall(
            RecallFrame(filterChain: [.sensitivityAtMost(.elevated),
                                      .currentlyBelieve, .userConfirmed]),
            now: TestInstant.now
        )
        let rows = await drain(stream)
        #expect(rows.count == 1)
    }
}
