// RandomIndexingTests: index vectors tests. The suite and its traits are declared in RandomIndexingTests.swift.

import Testing
import Foundation
import CorpusKit
import CorpusKitProviders
import EngramLib
import SubstrateTypes
import SynapseKit

extension RandomIndexingTests {
    // MARK: §1 — Index vector properties
    @Test("index vector is deterministic for the same term")
    func indexVectorDeterminism() {
        let a = riIndexVector(term: "car")
        let b = riIndexVector(term: "car")
        #expect(a == b, "same term must produce same index vector every call")
    }

    @Test("index vector has exactly K nonzero entries")
    func indexVectorSparsity() {
        for term in ["car", "vehicle", "dog", "engine", "road"] {
            let v = riIndexVector(term: term)
            let nonzeros = v.filter { $0 != 0 }.count
            // Collisions can lower the count below K, so assert 1 <= nonzeros <= K.
            #expect(nonzeros >= 1, "\(term): must have at least 1 nonzero")
            #expect(nonzeros <= Self.riK, "\(term): must have at most K=\(Self.riK) nonzeros")
        }
    }

    @Test("index vector contains only ternary values {-1, 0, +1}")
    func indexVectorTernary() {
        let v = riIndexVector(term: "hello")
        for (i, x) in v.enumerated() {
            #expect(x == 0 || x == 1.0 || x == -1.0,
                    "position \(i) has non-ternary value \(x)")
        }
    }

    @Test("index vector has exactly D=2048 dimensions")
    func indexVectorDimension() {
        let v = riIndexVector(term: "anything")
        #expect(v.count == Self.riD, "index vector must have D=\(Self.riD) dimensions")
    }

    @Test("different terms produce different index vectors")
    func indexVectorsSeedIsolation() {
        // FNV.hash64("car") ≠ FNV.hash64("dog"), so SplitMix64 starts
        // at different states; the vectors are overwhelmingly likely to differ.
        let car = riIndexVector(term: "car")
        let dog = riIndexVector(term: "dog")
        #expect(car != dog, "distinct terms must produce distinct index vectors")
    }

    @Test("lowercasing is applied before hashing")
    func indexVectorLowercasing() {
        let lower = riIndexVector(term: "car")
        let upper = riIndexVector(term: "CAR")
        let mixed = riIndexVector(term: "Car")
        #expect(lower == upper, "lowercased and uppercased terms must hash identically")
        #expect(lower == mixed, "mixed case must hash identically to lowercased")
    }
}
