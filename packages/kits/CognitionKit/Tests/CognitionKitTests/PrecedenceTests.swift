// Over 150 lines: one suite's tests; the small-files rule starts a new test file past 300 lines.

import Testing
import Foundation
import GeniusLocusKit
import LocusKit
import NeuronKit
import SubstrateML
import SubstrateTypes
@testable import CognitionKit
import CognitionKitTestSupport

/// PrecedenceTests — temporal causality antecedent recipe (Lens 3, Prediction).
/// Verifies the recipe result equals the lens result on the same shaped
/// input (C-3), and the degenerate paths are guarded (B-8).
@Suite("PrecedenceTests")
struct PrecedenceTests {

    /// Shared capture and window anchor keeps temporal comparisons independent of the wall clock.
    private let fixedNow = Date(timeIntervalSince1970: 1_700_000_000)

    // CK-PR-1: recipe result equals the lens result on the same scripted entries.
    @Test("recipe result matches direct lens call on same shaped input")
    func recipeResultMatchesDirectLensCall() async throws {
        let handle = makeTestHandle()
        let now = fixedNow
        let window = now.addingTimeInterval(-3600)...now
        let drawers = (0..<3).map { i in
            makeTestDrawer(id: String(format: "00000000-0000-4000-8000-%012d", i),
                           parentNodeId: "lab", filedAt: now.addingTimeInterval(Double(i - 2)))
        }
        let ids = Set(drawers.map { $0.id.lowercased() })
        let entries = (0..<3).map { i in
            TemporalAuditEntry(
                hlc: HLC(physicalTime: 1_699_999_998_000 + Int64(i) * 1_000, logicalCount: 0, nodeID: 1),
                fieldCoords: [TemporalFieldCoord(fieldPath: "room", valueRepr: "string:lab")])
        }
        let fake = RecipeEstateReadsFake()
        await fake.scriptGlkDrawerIDsForEventTimeWindow { _, requested in requested == window ? ids : [] }
        await fake.scriptAllDrawers { _, _, _ in drawers }
        await fake.scriptGlkEventLagPairs { _, requested, _, allowed in
            guard requested == window, allowed == ids else { return [] }
            return entries
        }

        // Fold with the same window used by the recipe.
        let foldResult = TemporalCausalityFold.fold(
            entries: entries,
            windowMinutes: 128,
            startWatermark: .zero)
        let deltas = foldResult.deltas

        // Pick any target if deltas exist, otherwise use a dummy.
        let target: TemporalFieldCoord
        if let first = deltas.first {
            target = first.0.target
        } else {
            target = TemporalFieldCoord(fieldPath: "room", valueRepr: "string:lab")
        }

        let expected = NeuronKit.precedence(pairs: deltas, target: target, k: 3)

        // Run the recipe.
        let out = try await Precedence.run(
            reads: fake, handle: handle,
            window: window,
            target: target,
            k: 3,
            now: now)

        #expect(out.antecedents == expected,
                "recipe result must equal the direct lens call on the same shaped input")
        #expect(out.entryCount == entries.count)
    }

    // CK-PR-2: empty estate → empty antecedent list and zero entries (B-8).
    @Test("empty estate is guarded")
    func emptyEstateIsGuarded() async throws {
        let handle = makeTestHandle()
        let fake = RecipeEstateReadsFake()
        await fake.scriptGlkDrawerIDsForEventTimeWindow { _, _ in [] }
        await fake.scriptAllDrawers { _, _, _ in [] }
        await fake.scriptGlkEventLagPairs { _, _, _, _ in [] }
        let now = fixedNow
        let window = fixedNow.addingTimeInterval(-3600)...now
        let target = TemporalFieldCoord(fieldPath: "room", valueRepr: "string:study")

        let out = try await Precedence.run(
            reads: fake, handle: handle,
            window: window,
            target: target,
            k: 5,
            now: now)

        #expect(out.antecedents.isEmpty)
        #expect(out.entryCount == 0)
    }

    // CK-PR-3: k = 0 → empty antecedent list (B-8).
    @Test("k zero is guarded")
    func kZeroIsGuarded() async throws {
        let handle = makeTestHandle()
        let now = fixedNow
        let drawer = makeTestDrawer(parentNodeId: "study", filedAt: now)
        let ids: Set<String> = [drawer.id.lowercased()]
        let fake = RecipeEstateReadsFake()
        await fake.scriptGlkDrawerIDsForEventTimeWindow { _, _ in ids }
        await fake.scriptAllDrawers { _, _, _ in [drawer] }
        await fake.scriptGlkEventLagPairs { _, _, _, _ in [] }
        let window = fixedNow.addingTimeInterval(-3600)...now
        let target = TemporalFieldCoord(fieldPath: "room", valueRepr: "string:study")

        let out = try await Precedence.run(
            reads: fake, handle: handle,
            window: window,
            target: target,
            k: 0,
            now: now)

        #expect(out.antecedents.isEmpty)
    }

    // CK-PR-4 (Option A): drawer whose eventTime is outside the window must not
    // contribute audit entries to the precedence fold. The window filter gates
    // WHICH drawers participate by eventTime (not by HLC ingest time).
    // Implementation: Precedence.run calls glkDrawerIDsForEventTimeWindow, which
    // uses .structured (no-blob) hydration to build the allowed-ID set without
    // loading content blobs.
    @Test("drawer outside eventTime window contributes zero entries")
    func drawerOutsideEventTimeWindowContributesZeroEntries() async throws {
        let handle = makeTestHandle()
        let now = fixedNow

        // The future window is offset from the fixed capture instant;
        // eventTime and filedAt both equal that instant, outside this range.
        let futureStart = fixedNow.addingTimeInterval(7200)  // +2h from now
        let futureEnd   = fixedNow.addingTimeInterval(10800) // +3h from now
        let window = futureStart...futureEnd

        // One drawer captured at the fixed instant: GLK files it with eventTime
        // and filedAt equal to that instant, and its capture audit entry carries
        // that instant's HLC and the room coordinate.
        let drawer = makeTestDrawer(
            id: "00000000-0000-4000-8000-000000000001", content: "outside-window",
            parentNodeId: "lab", filedAt: now, eventTime: now)
        let entry = TemporalAuditEntry(
            hlc: HLC(physicalTime: 1_700_000_000_000, logicalCount: 0, nodeID: 1),
            fieldCoords: [TemporalFieldCoord(fieldPath: "room", valueRepr: "string:lab")])
        let fake = RecipeEstateReadsFake()
        // As GLK answers: the window read returns the lowercased ids of drawers
        // whose eventTime falls in the window, and the lag-pair read keeps an
        // entry only when its HLC instant is in the window and, given an allowed
        // set, its drawer is in that set.
        await fake.scriptGlkDrawerIDsForEventTimeWindow { _, requested in
            requested.contains(drawer.eventTime) ? [drawer.id.lowercased()] : []
        }
        await fake.scriptAllDrawers { _, _, _ in [drawer] }
        await fake.scriptGlkEventLagPairs { _, requested, _, allowed in
            guard requested.contains(now), allowed?.contains(drawer.id.lowercased()) ?? true else { return [] }
            return [entry]
        }

        let target = TemporalFieldCoord(fieldPath: "room", valueRepr: "string:lab")
        let out = try await Precedence.run(
            reads: fake, handle: handle,
            window: window,
            target: target,
            k: 5,
            now: fixedNow)

        // The drawer is outside the eventTime window, so no entries flow to the
        // fold. Entry count must be zero.
        #expect(
            out.entryCount == 0,
            "drawer with eventTime outside the window must contribute 0 entries; got: \(out.entryCount)"
        )
    }
}
