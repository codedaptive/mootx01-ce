// ShingleSimilarityTests.swift
//
// Test suite for Sources/SubstrateML/ShingleSimilarity.swift. It asserts the
// closed-form properties of the character-shingle Jaccard and the edge-case
// contract (short strings, empty strings, both-empty). Bit-identity is enforced
// by the conformance harness (vectors/shingle_similarity.json).

import Testing
@testable import SubstrateML

@Suite("ShingleSimilarity")
struct ShingleSimilarityTests {

    // MARK: - shingles()

    @Test("empty input has no shingles")
    func emptyHasNoShingles() {
        #expect(ShingleSimilarity.shingles("").isEmpty)
    }

    @Test("windows run over Unicode scalars, so a combining sequence shingles as the Rust twin does")
    func windowsOverUnicodeScalars() {
        // "a" + U+0301 (combining acute) + "bc": three Characters, four scalars.
        // Windows are over scalars: {"a\u{0301}b", "\u{0301}bc"}.
        #expect(ShingleSimilarity.shingles("a\u{0301}bc") == ["a\u{0301}b", "\u{0301}bc"])
        // Two scalars collapse to the whole string even though it is one Character.
        #expect(ShingleSimilarity.shingles("e\u{0301}") == ["e\u{0301}"])
    }

    @Test("short input returns the whole lowercased string as one shingle")
    func shortInputWholeString() {
        #expect(ShingleSimilarity.shingles("ab") == ["ab"])
        #expect(ShingleSimilarity.shingles("AB") == ["ab"])
        #expect(ShingleSimilarity.shingles("x") == ["x"])
    }

    @Test("windows are three-character lowercased")
    func windowsThreeChar() {
        #expect(ShingleSimilarity.shingles("catdog") == ["cat", "atd", "tdo", "dog"])
        #expect(ShingleSimilarity.shingles("CatDog") == ["cat", "atd", "tdo", "dog"])
    }

    // MARK: - similarity()

    @Test("identical strings score exactly 1.0")
    func identicalScoresOne() {
        #expect(ShingleSimilarity.similarity("organic chemistry", "organic chemistry") == 1.0)
    }

    @Test("disjoint strings score exactly 0.0")
    func disjointScoresZero() {
        #expect(ShingleSimilarity.similarity("abcdef", "ghijkl") == 0.0)
    }

    @Test("both-empty inputs score 0.0")
    func bothEmptyScoresZero() {
        #expect(ShingleSimilarity.similarity("", "") == 0.0)
    }

    @Test("one-empty input scores 0.0 (no intersection)")
    func oneEmptyScoresZero() {
        #expect(ShingleSimilarity.similarity("", "catdog") == 0.0)
        #expect(ShingleSimilarity.similarity("catdog", "") == 0.0)
    }

    @Test("partial overlap is the intersection/union ratio")
    func partialOverlapIsRatio() {
        // "abcd" -> {abc, bcd}; "abce" -> {abc, bce}.
        // intersection {abc} = 1; union {abc, bcd, bce} = 3.
        #expect(ShingleSimilarity.similarity("abcd", "abce") == Float32(1) / Float32(3))
    }

    @Test("similarity is symmetric")
    func symmetric() {
        let ab = ShingleSimilarity.similarity("organic chemistry", "organic physics")
        let ba = ShingleSimilarity.similarity("organic physics", "organic chemistry")
        #expect(ab == ba)
    }

    @Test("result is always in [0, 1]")
    func inUnitRange() {
        let pairs = [("hello world", "hello there"),
                     ("abc", "xyz"),
                     ("aaa", "aaaa"),
                     ("the quick brown fox", "the quick brown dog")]
        for (a, b) in pairs {
            let s = ShingleSimilarity.similarity(a, b)
            #expect(s >= 0 && s <= 1)
        }
    }
}
