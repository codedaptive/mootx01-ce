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
private let mindOverlapCaptureNow = Date(timeIntervalSince1970: 1_800_000_000)

/// MindOverlapLens — federated lens (category 9, SPEC § 4.2),
/// privacy-preserving. Each estate's drawers are recalled and fingerprinted
/// locally under a SHARED hyperplane family, then reduced to ONE
/// differentially-private aggregate. The final overlap comparison uses only
/// the two aggregates; no individual drawer content crosses the estate
/// boundary. Handles use fixed estate UUIDs so the shared
/// family + DP seed (derived from both UUIDs) are deterministic — random
/// UUIDs would make the seeded noise, and the test, flaky. Swift peer of
/// run_mind_overlap.
@Suite("MindOverlapLensTests")
struct MindOverlapLensTests {

    private var unconfirmed: LocusKit.RecallFrame {
        LocusKit.RecallFrame(filterChain: [.unconfirmed])
    }

    private func fixedUUID(_ fill: UInt8) -> UUID {
        UUID(uuid: (fill, fill, fill, fill, fill, fill, fill, fill,
                    fill, fill, fill, fill, fill, fill, fill, fill))
    }

    // CK-MO-1: two estates with the SAME memories overlap more than an
    // estate and one with disjoint memories — computed only from the DP
    // summaries. The privacy-preserving overlap distinguishes convergent
    // from divergent minds.
    @Test("convergent minds overlap more than divergent ones")
    func convergentOverlapsMoreThanDivergent() async throws {
        let a = makeTestHandle(estateUUID: fixedUUID(1))
        let twin = makeTestHandle(estateUUID: fixedUUID(2))
        let other = makeTestHandle(estateUUID: fixedUUID(3))

        // A and its twin share the same lattice anchors (concepts 1xx);
        // "other" is anchored in a disjoint region (concepts 6xx).
        let concepts = ["100", "110", "120", "130", "140", "150"]
        let rowsA = concepts.enumerated().map { i, udc in
            makeTestDrawer(content: "philosophy note \(i)", parentNodeId: "study-a", filedAt: mindOverlapCaptureNow, udcCode: udc)
        }
        let rowsTwin = concepts.enumerated().map { i, udc in
            makeTestDrawer(content: "philosophy note \(i)", parentNodeId: "study-twin", filedAt: mindOverlapCaptureNow, udcCode: udc)
        }
        let rowsOther = ["600", "610", "620", "630", "640", "650"].enumerated().map { i, udc in
            makeTestDrawer(content: "cooking note \(i)", parentNodeId: "kitchen", filedAt: mindOverlapCaptureNow, udcCode: udc)
        }
        let fake = RecipeEstateReadsFake(recallFrame: { handle, _ in
            if handle == a { return rowsA }
            if handle == twin { return rowsTwin }
            if handle == other { return rowsOther }
            return []
        })

        let convergent = try await MindOverlapLens.run(
            reads: fake, handleA: a, handleB: twin, frame: unconfirmed, now: mindOverlapCaptureNow)
        let divergent = try await MindOverlapLens.run(
            reads: fake, handleA: a, handleB: other, frame: unconfirmed, now: mindOverlapCaptureNow)
        #expect((await fake.calls).filter { $0.hasPrefix("recall(frame)") && $0.hasSuffix(" now: 1800000000.0") }.count == 4,
                "every recall runs at the caller's instant")

        #expect(convergent.overlap > divergent.overlap,
                "convergent minds overlap more")
    }

    // CK-MO-2: an empty estate yields zero overlap (guarded).
    @Test("an empty estate is guarded to zero overlap")
    func emptyEstateIsGuarded() async throws {
        let a = makeTestHandle(estateUUID: fixedUUID(4))
        let b = makeTestHandle(estateUUID: fixedUUID(5))
        let rowsA = [makeTestDrawer(content: "alpha", parentNodeId: "study", filedAt: mindOverlapCaptureNow, udcCode: "100")]
        let fake = RecipeEstateReadsFake(recallFrame: { handle, _ in handle == a ? rowsA : [] })
        // b is empty

        let out = try await MindOverlapLens.run(
            reads: fake, handleA: a, handleB: b, frame: unconfirmed, now: mindOverlapCaptureNow)

        #expect(out.overlap == 0)
        // a has 1 drawer, b is empty — both below the k-anonymity floor, so
        // both report insufficient (exact counts are not exposed).
        #expect(out.aSufficient == false)
        #expect(out.bSufficient == false)
    }
}
