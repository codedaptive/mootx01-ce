import CorpusKitTestSupport
import Foundation
import Testing
import PersistenceKit
@testable import PersistenceKitSQLite
@testable import CorpusKit
import CorpusKitProviders
import SynapseKit
import EngramLib

// MARK: - §2: cosineSimilarity — inline dot-product unit tests
@Suite("§2 cosineSimilarity — inline L2-normalized dot product", .serialized, .scratchDirectory)
struct CosineSimilarityTests {

    // §2a — identical unit vectors → 1.0
    @Test("identical unit vectors → cosine 1.0") func identical() {
        let a: [Float] = [1.0, 0.0, 0.0]
        let b: [Float] = [1.0, 0.0, 0.0]
        let c = SubSpanScoring.cosineSimilarity(a, b)
        #expect(abs(c - 1.0) < 0.0001, "identical vectors must produce cosine 1.0; got \(c)")
    }

    // §2b — orthogonal unit vectors → 0.0
    @Test("orthogonal unit vectors → cosine 0.0") func orthogonal() {
        let a: [Float] = [1.0, 0.0]
        let b: [Float] = [0.0, 1.0]
        let c = SubSpanScoring.cosineSimilarity(a, b)
        #expect(abs(c) < 0.0001, "orthogonal vectors must produce cosine 0.0; got \(c)")
    }

    // §2c — opposite unit vectors → -1.0
    @Test("opposite unit vectors → cosine -1.0") func opposite() {
        let a: [Float] = [1.0, 0.0]
        let b: [Float] = [-1.0, 0.0]
        let c = SubSpanScoring.cosineSimilarity(a, b)
        #expect(abs(c - (-1.0)) < 0.0001, "opposite vectors must produce cosine -1.0; got \(c)")
    }

    // §2d — non-unit vectors: cosine is L2-normalized, so scale doesn't matter.
    @Test("non-unit same-direction vectors → cosine 1.0") func nonUnitSameDirection() {
        let a: [Float] = [2.0, 0.0]
        let b: [Float] = [5.0, 0.0]
        let c = SubSpanScoring.cosineSimilarity(a, b)
        #expect(abs(c - 1.0) < 0.0001, "scaled same-direction vectors must produce cosine 1.0; got \(c)")
    }

    // §2e — zero vector → 0.0 (safe fallback, no divide by zero).
    @Test("zero vector → cosine 0.0 (safe fallback)") func zeroVector() {
        let a: [Float] = [1.0, 0.0]
        let z: [Float] = [0.0, 0.0]
        let c = SubSpanScoring.cosineSimilarity(a, z)
        #expect(c == 0.0, "zero-norm vector must produce cosine 0.0 (safe fallback); got \(c)")
    }

    // §2f — empty vectors → 0.0 (length mismatch guard).
    @Test("empty vectors → cosine 0.0") func emptyVectors() {
        let c = SubSpanScoring.cosineSimilarity([], [])
        #expect(c == 0.0, "empty vectors must produce cosine 0.0; got \(c)")
    }

    // §2g — mismatched lengths → 0.0 (guard fires).
    @Test("mismatched-length vectors → cosine 0.0") func mismatchedLength() {
        let a: [Float] = [1.0, 0.0]
        let b: [Float] = [1.0, 0.0, 0.0]
        let c = SubSpanScoring.cosineSimilarity(a, b)
        #expect(c == 0.0, "mismatched-length vectors must produce cosine 0.0; got \(c)")
    }
}
