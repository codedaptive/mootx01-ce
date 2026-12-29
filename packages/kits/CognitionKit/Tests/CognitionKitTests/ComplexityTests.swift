import Testing
import Foundation
import GeniusLocusKit
import LocusKit
import NeuronKit
import PersistenceKit
import PersistenceKitInMemory
@testable import CognitionKit
import CognitionKitTestSupport

/// ComplexityTests — Shannon entropy recipe (Lens 4, Topics).
/// Verifies the recipe result equals the lens result on the same shaped
/// input (C-3), and the degenerate paths are guarded (B-8).
@Suite("ComplexityTests")
struct ComplexityTests {

    /// Shared capture and window anchor keeps temporal comparisons independent of the wall clock.
    private let fixedNow = Date(timeIntervalSince1970: 1_700_000_000)

    private var unconfirmed: LocusKit.RecallFrame {
        LocusKit.RecallFrame(filterChain: [.unconfirmed])
    }

    // CK-CM-1: recipe result equals the lens result on the same shaped input.
    // Recalls via frame, derives the distribution manually, calls the lens
    // directly, and asserts output equality.
    @Test("recipe result matches direct lens call on same shaped input")
    func recipeResultMatchesDirectLensCall() async throws {
        let handle = makeTestHandle()
        let now = fixedNow
        // Three drawers: two in "research", one in "reading".
        let drawers = [
            makeTestDrawer(content: "r1", parentNodeId: "research", filedAt: now),
            makeTestDrawer(content: "r2", parentNodeId: "research", filedAt: now),
            makeTestDrawer(content: "reading-note", parentNodeId: "reading", filedAt: now),
        ]
        let fake = RecipeEstateReadsFake(recallFrame: { _, _ in drawers })

        // Manually replicate what Complexity.run does for fieldA = "room".
        var freq: [String: Int] = [:]
        for d in drawers { freq[d.parentNodeId, default: 0] += 1 }
        let keys = freq.keys.sorted()
        let countsA = keys.map { Float32(freq[$0]!) }
        let expected = NeuronKit.complexity(countsA: countsA, countsB: nil, joint: nil)

        // Run the recipe.
        let out = try await Complexity.run(
            reads: fake, handle: handle,
            frame: unconfirmed,
            fieldA: "room",
            now: now)

        #expect(out.result == expected,
                "recipe result must equal the direct lens call on the same shaped input")
        #expect(out.totalCount == drawers.count)
    }

    // CK-CM-2: mutual information is computed when both fieldA and fieldB are
    // supplied. Uses "room" × "embeddingModelID" so both fields are controllable
    // at capture time.
    @Test("mutual information is present when both fields supplied")
    func mutualInformationIsPresentWithTwoFields() async throws {
        let handle = makeTestHandle()
        let now = fixedNow

        // Four drawers spanning two rooms × two embedding model IDs.
        let drawers = [
            makeTestDrawer(content: "a", parentNodeId: "lab", filedAt: now, embeddingModelID: "model-a"),
            makeTestDrawer(content: "b", parentNodeId: "lab", filedAt: now, embeddingModelID: "model-b"),
            makeTestDrawer(content: "c", parentNodeId: "office", filedAt: now, embeddingModelID: "model-a"),
            makeTestDrawer(content: "d", parentNodeId: "office", filedAt: now, embeddingModelID: "model-b"),
        ]
        let fake = RecipeEstateReadsFake(recallFrame: { _, _ in drawers })

        let out = try await Complexity.run(
            reads: fake, handle: handle,
            frame: unconfirmed,
            fieldA: "room",
            fieldB: "embeddingModelID",
            now: now)

        #expect(out.result.entropyB != nil,
                "entropy of fieldB must be present")
        #expect(out.result.mutualInformation != nil,
                "mutual information must be present when joint distribution is supplied")
    }

    // CK-CM-3: empty estate yields zero entropy (B-8).
    @Test("empty estate is guarded")
    func emptyEstateIsGuarded() async throws {
        let handle = makeTestHandle()
        let fake = RecipeEstateReadsFake(recallFrame: { _, _ in [] })
        let now = fixedNow

        let out = try await Complexity.run(
            reads: fake, handle: handle,
            frame: unconfirmed,
            fieldA: "room",
            now: now)

        #expect(out.result.entropyA == 0.0)
        #expect(out.totalCount == 0)
    }
}
