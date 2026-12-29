// RandomIndexingTests fixtures: the helpers, fakes and fixtures its test files share.

import Testing
import Foundation
import CorpusKit
import CorpusKitProviders
import EngramLib
import SubstrateTypes
import SynapseKit

extension RandomIndexingTests {
    // MARK: - Shared canonical fixture
    //
    // This fixture is the conformance contract between the Swift and Rust ports.
    // The values here are computed from the algorithm specification:
    //   seed = FNV.hash64(term), rng = SplitMix64(seed),
    //   2*K draws in (pos=next()%D, sign=(next()&1)==1?+1:-1) interleaved pairs.
    //
    // The Rust test
    // (rust-providers/tests/random_indexing_tests/canonical_index_vectors.rs
    // and canonical_trained_vectors.rs) uses
    // the SAME term strings, corpus, and expected values to assert bit-identity.
    /// Fixed mini-corpus for training. Terms are lowercased; the provider
    /// tokenises via the shared keywordTokenize path.
    static let riCorpus: [[String]] = [
        ["car", "engine", "drive", "road", "vehicle"],
        ["vehicle", "road", "transport", "car", "fuel"],
        ["engine", "fuel", "combustion", "power", "car"],
        ["dog", "bark", "run", "fetch", "animal"],
        ["animal", "run", "cat", "dog", "pet"],
    ]

    // MARK: - Utility
    /// Cosine similarity between two unit-length vectors.
    /// Pre-condition: both vectors are L2-normalised (enforced by embedFloat).
    func cosineSimilarity(_ a: [Float], _ b: [Float]) -> Float {
        precondition(a.count == b.count, "cosineSimilarity: dimension mismatch")
        var dot: Float = 0
        for i in 0..<a.count { dot += a[i] * b[i] }
        return dot
    }

    /// Parameters pinned for all conformance tests.
    /// Any change here requires regenerating canonical vectors on BOTH ports.
    static let riD: Int = 2048      // riDimension
    static let riK: Int = 10        // riNonzeros
    static let riW: Int = 4         // riWindow

    struct RICanonicalFixture: Decodable {
        struct Index: Decodable { let term: String; let nonzeroPositions: [Int]; let signs: [Int] }
        struct Context: Decodable { let term: String; let floatBits: [UInt32] }
        struct Embedding: Decodable {
            let text: String, block0: UInt64, block1: UInt64, block2: UInt64, block3: UInt64
            let floatBits: [UInt32]
        }
        let riD: Int, riK: Int, riW: Int, projectionSeed: UInt64
        let corpus: [[String]], indexVectors: [Index], contextVectors: [Context], documentEmbeddings: [Embedding]
    }
}
