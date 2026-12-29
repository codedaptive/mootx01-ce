// JacobiSVD+TournamentRoundsTests.swift
//
// Unit tests of `JacobiSVD.tournamentRounds` (JacobiSVD+TournamentRounds.swift).

import Testing
@testable import SubstrateML

extension JacobiSVDTests {
    // MARK: - Tournament schedule (the parallel-Jacobi contract)

    /// Every unordered pair appears exactly once per cycle — the coverage half of the schedule contract.
    @Test("tournament schedule: exactly-once pair coverage")
    func tournamentCoversEveryPairExactlyOnce() {
        for n in [2, 3, 4, 5, 7, 8, 16, 33, 64, 512] {
            let rounds = JacobiSVD.tournamentRounds(n)
            var seen = Set<Int>()
            var invalidPairs = 0
            var repeatedPairs = 0
            for round in rounds {
                for pair in round {
                    invalidPairs += pair.p < pair.q && pair.q < n ? 0 : 1
                    repeatedPairs += seen.insert(pair.p * n + pair.q).inserted ? 0 : 1
                }
            }
            #expect(invalidPairs == 0 && repeatedPairs == 0 && seen.count == n * (n - 1) / 2,
                    "n=\(n): \(invalidPairs) invalid pairs, \(repeatedPairs) repeated pairs, coverage \(seen.count)/\(n * (n - 1) / 2)")
        }
    }

    /// Pairs within a round are column-disjoint — the aliasing-safety half of the schedule contract.
    @Test("tournament schedule: in-round column disjointness")
    func tournamentRoundsAreColumnDisjoint() {
        for n in [2, 3, 4, 5, 7, 8, 16, 33, 64, 512] {
            var reusedColumns = 0
            for round in JacobiSVD.tournamentRounds(n) {
                var cols = Set<Int>()
                for pair in round {
                    reusedColumns += cols.insert(pair.p).inserted ? 0 : 1
                    reusedColumns += cols.insert(pair.q).inserted ? 0 : 1
                }
            }
            #expect(reusedColumns == 0, "n=\(n): \(reusedColumns) column reuses within rounds")
        }
    }

    /// Schedule pin: FNV-1a over the canonical serialization of the
    /// n=512 (production vocab cap) schedule must equal the pinned hash
    /// (cargo test emit_schedule_hash -- --nocapture). Pure integer arithmetic,
    /// deterministic by construction.
    @Test("tournament schedule: n=512 hash matches Rust pin")
    func tournamentScheduleHashMatchesRust() {
        var h: UInt64 = 0xcbf29ce484222325
        func eat(_ x: Int) {
            var v = UInt64(x).littleEndian
            withUnsafeBytes(of: &v) { raw in
                for b in raw {
                    h ^= UInt64(b)
                    h = h &* 0x100000001b3
                }
            }
        }
        for round in JacobiSVD.tournamentRounds(512) {
            eat(round.count)
            for pair in round {
                eat(pair.p)
                eat(pair.q)
            }
        }
        #expect(h == 0x14155E8815784E0A, "schedule hash must match the Rust pin")
    }
}
