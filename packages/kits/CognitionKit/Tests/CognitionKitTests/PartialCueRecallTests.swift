import Testing
import Foundation
import GeniusLocusKit
import LocusKit
import NeuronKit
import PersistenceKit
import PersistenceKitInMemory
@testable import CognitionKit
import CognitionKitTestSupport

/// Fixed capture instant keeps fixture filing times deterministic.
private let partialCueRecallCaptureNow = Date(timeIntervalSince1970: 1_800_000_000)

/// PartialCueRecall (FeelsLike / AboutThis / FromThen) — associative
/// lens (category 7, SPEC § 4.2). One anchor memory, three different
/// recalls depending which fingerprint block you query: memories that
/// FEEL structurally like it, that are ABOUT the same concept, or that
/// are FROM the same period. The cue is one drawer; the lens is which
/// facet you match on. Read-only. Swift peer of run_partial_cue_recall.
@Suite("PartialCueRecallTests")
struct PartialCueRecallTests {

    private var unconfirmed: LocusKit.RecallFrame {
        LocusKit.RecallFrame(filterChain: [.unconfirmed])
    }

    // CK-FL-1: the lens runs on scripted reads — computes per-drawer
    // fingerprints, excludes the anchor, and ranks the rest by
    // partial-cue similarity. The anchor never appears in its own
    // results, and every other memory does.
    @Test("runs end-to-end and never ranks the anchor against itself")
    func runsAndExcludesAnchor() async throws {
        let handle = makeTestHandle()
        let anchor = UUID().uuidString, second = UUID().uuidString, third = UUID().uuidString
        let drawers = [
            makeTestDrawer(id: anchor, content: "the spec for the lattice anchor system", parentNodeId: "study", filedAt: partialCueRecallCaptureNow),
            makeTestDrawer(id: second, content: "another note about lattice anchors and codes", parentNodeId: "study", filedAt: partialCueRecallCaptureNow),
            makeTestDrawer(id: third, content: "grocery list eggs milk bread", parentNodeId: "kitchen", filedAt: partialCueRecallCaptureNow),
        ]
        let fake = RecipeEstateReadsFake(recallFrame: { _, _ in drawers })

        let out = try await PartialCueRecall.run(
            reads: fake, handle: handle, frame: unconfirmed,
            anchorID: anchor, mode: .feelsLike, k: 5, now: partialCueRecallCaptureNow)
        #expect((await fake.calls).filter { $0.hasPrefix("recall(frame)") && $0.hasSuffix(" now: 1800000000.0") }.count == 1,
                "every recall runs at the caller's instant")

        let ids = out.map(\.id)
        #expect(!ids.contains(anchor), "the anchor is never ranked against itself")
        #expect(ids.contains(second) && ids.contains(third), "every other memory is ranked")
        #expect(out.count == 2)
    }

    // CK-FL-2: an anchor id not in the recalled set is an error — the
    // cue points at nothing.
    @Test("an unknown anchor throws")
    func unknownAnchorThrows() async throws {
        let handle = makeTestHandle()
        let drawers = [makeTestDrawer(content: "only memory", parentNodeId: "study", filedAt: partialCueRecallCaptureNow)]
        let fake = RecipeEstateReadsFake(recallFrame: { _, _ in drawers })

        await #expect(throws: AnchorNotInRecalledSetError(anchorID: "no-such-id")) {
            _ = try await PartialCueRecall.run(
                reads: fake, handle: handle, frame: unconfirmed,
                anchorID: "no-such-id", mode: .aboutThis, k: 5, now: partialCueRecallCaptureNow)
        }
    }

    // CK-FL-3: the three cue modes are distinct lenses over one cue —
    // each mode queries a different (match, differ) block pair, and the
    // result is a deterministic function of the estate + mode.
    @Test("each cue mode is deterministic")
    func cueModesAreDeterministic() async throws {
        let handle = makeTestHandle()
        let anchor = UUID().uuidString
        let drawers = [makeTestDrawer(id: anchor, content: "anchor memory about chemistry", parentNodeId: "study", filedAt: partialCueRecallCaptureNow)]
            + (0..<3).map { i in
                makeTestDrawer(content: "note number \(i) about various things", parentNodeId: "study", filedAt: partialCueRecallCaptureNow)
            }
        let fake = RecipeEstateReadsFake(recallFrame: { _, _ in drawers })

        for mode in [CueMode.feelsLike, .aboutThis, .fromThen] {
            let first = try await PartialCueRecall.run(
                reads: fake, handle: handle, frame: unconfirmed,
                anchorID: anchor, mode: mode, k: 3, now: partialCueRecallCaptureNow)
            let second = try await PartialCueRecall.run(
                reads: fake, handle: handle, frame: unconfirmed,
                anchorID: anchor, mode: mode, k: 3, now: partialCueRecallCaptureNow)
            #expect(first == second, "mode \(mode) is deterministic")
        }
    }
}
