// CountVector256Tests.swift
//
// Per-type suite for CountVector256, the lossless bundle-algebra fold.
// Mirrors the Rust `count_vector/tests.rs` set:
//   accumulate_counts_set_bits, empty_vector_is_identity,
//   tree_fold_equals_direct_accumulation, merge_is_commutative_and_associative,
//   majority_vote_strict_threshold, profile_is_count_over_n,
//   count_vector_wire_shape, merge_with_zero_is_identity,
//   majority_vote_differs_from_or_reduce,
//   count_vector_decode_refuses_wrong_counts_length.

import Foundation
import Testing
@testable import SubstrateTypes

@Suite("CountVector256 bundle fold")
struct CountVector256Tests {

    /// Twin of `count_vector_wire_shape` in the Rust count_vector/tests.rs.
    @Test func countVectorWireShape() throws {
        let vector = CountVector256.fold([withBits([0, 5]), withBits([0, 255])])
        let json = try JSONEncoder().encode(vector)
        let wire = try #require(try JSONSerialization.jsonObject(with: json) as? [String: Any])
        #expect(Set(wire.keys) == Set(["counts", "n"]))
        #expect(wire["n"] as? Int == 2)
        let counts = try #require(wire["counts"] as? [Int])
        #expect(counts.count == 256)
        var expected = [Int](repeating: 0, count: 256)
        expected[0] = 2
        expected[5] = 1
        expected[255] = 1
        #expect(counts == expected)
        #expect(try JSONDecoder().decode(CountVector256.self, from: json) == vector)
    }

    /// Twin of `count_vector_decode_refuses_wrong_counts_length` in the Rust count_vector/tests.rs.
    @Test func countVectorDecodeRefusesWrongCountsLength() throws {
        for length in [255, 257] {
            let json = try JSONSerialization.data(withJSONObject: [
                "counts": [Int](repeating: 0, count: length), "n": 0,
            ])
            do {
                _ = try JSONDecoder().decode(CountVector256.self, from: json)
                Issue.record("Expected dataCorrupted for \(length) counts")
            } catch {
                guard case DecodingError.dataCorrupted(let context) = error else {
                    Issue.record("Expected dataCorrupted, got \(error)")
                    continue
                }
                #expect(context.debugDescription.contains("counts must have exactly 256 entries"))
            }
        }
    }

    /// Twin of `merge_with_zero_is_identity` in the Rust count_vector/tests.rs.
    @Test func mergeWithZeroIsIdentity() {
        let vector = CountVector256.fold([withBits([0, 5]), withBits([0, 255])])
        var right = vector
        right.merge(.zero)
        #expect(right == vector)
        #expect(right.n == 2)
        #expect(right.counts[0] == 2)
        var left = CountVector256.zero
        left.merge(vector)
        #expect(left == vector)
        #expect(vector + .zero == vector)
    }

    /// Twin of `majority_vote_differs_from_or_reduce` in the Rust count_vector/tests.rs.
    @Test func majorityVoteDiffersFromOrReduce() {
        let members = [withBits([0, 1]), withBits([0, 2]), withBits([0, 3])]
        let majority = Fingerprint256(block0: 0x1, block1: 0, block2: 0, block3: 0)
        let union = Fingerprint256(block0: 0xF, block1: 0, block2: 0, block3: 0)
        #expect(CountVector256.fold(members).majorityVote() == majority)
        #expect(ORReduce.reduce(members) == union)
    }

    /// Deterministic fingerprint generator mirroring the Rust test's
    /// xorshift stream so the two legs fold the same inputs.
    private func fingerprints(seed: UInt64, count: Int) -> [Fingerprint256] {
        var state = seed &+ 0x9E37_79B9_7F4A_7C15
        func next() -> UInt64 {
            state ^= state << 13
            state ^= state >> 7
            state ^= state << 17
            return state
        }
        return (0..<count).map { _ in
            Fingerprint256(block0: next(), block1: next(), block2: next(), block3: next())
        }
    }

    private func withBits(_ bits: [Int]) -> Fingerprint256 {
        var blocks = [UInt64](repeating: 0, count: 4)
        for b in bits { blocks[b / 64] |= UInt64(1) << (b % 64) }
        return Fingerprint256(block0: blocks[0], block1: blocks[1],
                              block2: blocks[2], block3: blocks[3])
    }

    @Test("accumulate raises the count of each set bit")
    func accumulateCountsSetBits() {
        var cv = CountVector256.zero
        cv.accumulate(withBits([0, 64, 255]))
        #expect(cv.n == 1)
        #expect(cv.counts[0] == 1)
        #expect(cv.counts[64] == 1)
        #expect(cv.counts[255] == 1)
        #expect(cv.counts[1] == 0)
        #expect(cv.counts.reduce(0, +) == 3)
    }

    @Test("the empty vector is the fold identity")
    func emptyVectorIsIdentity() {
        let empty = CountVector256.zero
        #expect(empty.n == 0)
        #expect(empty.majorityVote() == .zero)
        #expect(empty.profile() == [Float](repeating: 0, count: 256))
    }

    @Test("tree-fold equals direct accumulation (mergeability)")
    func treeFoldEqualsDirectAccumulation() {
        let all = fingerprints(seed: 42, count: 300)
        let direct = CountVector256.fold(all)
        let g1 = CountVector256.fold(Array(all[0..<137]))
        let g2 = CountVector256.fold(Array(all[137..<255]))
        let g3 = CountVector256.fold(Array(all[255..<300]))
        let merged = g1 + g2 + g3
        #expect(merged == direct)
        #expect(merged.n == 300)
    }

    @Test("merge is commutative and associative")
    func mergeIsCommutativeAndAssociative() {
        let a = CountVector256.fold(fingerprints(seed: 1, count: 50))
        let b = CountVector256.fold(fingerprints(seed: 2, count: 70))
        let c = CountVector256.fold(fingerprints(seed: 3, count: 90))
        #expect(a + b == b + a)
        #expect((a + b) + c == a + (b + c))
    }

    @Test("majorityVote uses a strict threshold (2·c > n)")
    func majorityVoteStrictThreshold() {
        // bit 0: 3 of 4 (majority → set); bit 1: 2 of 4 (tie → clear);
        // bit 2: 1 of 4 (minority → clear).
        let members = [
            withBits([0, 1, 2]),
            withBits([0, 1]),
            withBits([0]),
            withBits([]),
        ]
        let cv = CountVector256.fold(members)
        #expect(cv.n == 4)
        #expect(cv.counts[0] == 3)
        #expect(cv.counts[1] == 2)
        #expect(cv.counts[2] == 1)
        let mv = cv.majorityVote()
        #expect(mv.bit(at: 0))   // strict majority sets the bit
        #expect(!mv.bit(at: 1))  // exact tie does not set the bit
        #expect(!mv.bit(at: 2))  // minority does not set the bit
    }

    @Test("profile is count over n")
    func profileIsCountOverN() {
        let members = [
            withBits([10]),
            withBits([10]),
            withBits([10]),
            withBits([]),
            withBits([]),
        ]
        let p = CountVector256.fold(members).profile()
        #expect(abs(p[10] - 0.6) < 1e-6)
        #expect(abs(p[11] - 0.0) < 1e-6)
    }
}
