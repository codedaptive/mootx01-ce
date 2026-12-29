import Testing
import Foundation
import GeniusLocusKit
import LocusKit
import NeuronKit
import PersistenceKit
import PersistenceKitInMemory
@testable import CognitionKit
import CognitionKitTestSupport

/// RhythmTests — fingerprint bit-activity periodicity recipe (Lens 2,
/// Prediction+Time).
/// Verifies the recipe result equals the lens result on the same shaped
/// input (C-3), and the degenerate paths are guarded (B-8).
@Suite("RhythmTests")
struct RhythmTests {

    /// Shared capture and window anchor keeps temporal comparisons independent of the wall clock.
    private let fixedNow = Date(timeIntervalSince1970: 1_700_000_000)

    // CK-RH-1: recipe result equals the lens result on the same shaped input.
    // Feeds the same scripted bit series to the lens and the recipe.
    @Test("recipe result matches direct lens call on same shaped input")
    func recipeResultMatchesDirectLensCall() async throws {
        let handle = makeTestHandle()
        let now = fixedNow
        let bit = 0
        let bucketSeconds = 64
        let bucketCount = 16
        let topK = 3
        let buckets = Array(repeating: false, count: 15) + [true]
        let fake = RecipeEstateReadsFake()
        await fake.scriptGlkFingerprintBitSeries { _, requestedBit, seconds, count, end in
            guard requestedBit == bit, seconds == bucketSeconds, count == bucketCount, end == now else {
                throw FakeUnscripted(verb: "glkFingerprintBitSeries arguments")
            }
            return buckets
        }

        let expected = NeuronKit.rhythm(
            buckets: buckets,
            bucketDurationSeconds: Double(bucketSeconds),
            topK: topK)

        // Run the recipe.
        let out = try await Rhythm.run(
            reads: fake, handle: handle,
            bit: bit,
            bucketSeconds: bucketSeconds,
            bucketCount: bucketCount,
            endingAt: now,
            topK: topK,
            now: now)

        #expect(out.periods == expected,
                "recipe result must equal the direct lens call on the same shaped input")
        #expect(out.bucketCount == buckets.count)
    }

    // CK-RH-2: empty estate, all-false bit series → empty period list (B-8).
    @Test("all-false bit series is guarded")
    func allFalseBitSeriesIsGuarded() async throws {
        let handle = makeTestHandle()
        let fake = RecipeEstateReadsFake()
        await fake.scriptGlkFingerprintBitSeries { _, _, _, count, _ in
            Array(repeating: false, count: count)
        }
        let now = fixedNow
        // No captures → all buckets are false.
        let out = try await Rhythm.run(
            reads: fake, handle: handle,
            bit: 0,
            bucketSeconds: 3600,
            bucketCount: 8,
            endingAt: now,
            topK: 3,
            now: now)

        // All-constant (all false) series yields empty periods.
        #expect(out.periods.isEmpty,
                "all-constant series carries no frequency information → empty result")
    }

    // CK-RH-3: topK = 0 → empty period list (B-8).
    @Test("topK zero is guarded")
    func topKZeroIsGuarded() async throws {
        let handle = makeTestHandle()
        let now = fixedNow
        let fake = RecipeEstateReadsFake()
        await fake.scriptGlkFingerprintBitSeries { _, _, _, count, _ in
            Array(repeating: false, count: count - 1) + [true]
        }
        let out = try await Rhythm.run(
            reads: fake, handle: handle,
            bit: 0,
            bucketSeconds: 60,
            bucketCount: 8,
            endingAt: now,
            topK: 0,
            now: now)

        #expect(out.periods.isEmpty)
    }
}
