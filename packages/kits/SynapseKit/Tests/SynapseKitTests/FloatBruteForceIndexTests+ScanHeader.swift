// FloatBruteForceIndexTests+ScanHeader.swift
//
// The float scan checks the resident-array header against its storage. The suite: FloatBruteForceIndexTests.swift; fixtures: FloatBruteForceIndexTests+Fixtures.swift.

import Foundation
import Testing
@testable import SynapseKit
import PersistenceKit

extension FloatBruteForceIndexTests {
    // MARK: - Regression: header/storage mismatch must not trap

    /// A resident array whose header claims more bytes than `storage` holds
    /// must be REFUSED, not scanned.
    ///
    /// The scan bounds `count * stride` against `storage.count` once and throws.
    /// If a future fast path deletes that check, this test traps instead of
    /// failing, which is the signal wanted.
    @Test("scan refuses an array whose header overruns its storage")
    func scanRefusesHeaderStorageMismatch() async throws {
        let good = buildArray(vectors: [(key("a"), [1.0, 0.0, 0.0, 0.0])])

        // Same storage, header claims four slots. Slots 1..3 have no bytes.
        let lying = ResidentVectorArray(
            kind: .float32,
            stride: good.stride,
            count: 4,
            storage: good.storage,
            keys: [key("a"), key("b"), key("c"), key("d")],
            modelPartitions: good.modelPartitions,
            tombstones: []
        )

        let idx = FloatBruteForceIndex()
        await idx.build(from: lying)
        await #expect(throws: SynapseKitError.self) {
            _ = try await idx.search(
                probe: payload([1.0, 0.0, 0.0, 0.0]), metric: .cosine, k: 1, filter: nil)
        }
    }

    /// The honest array still scans — the guard must not reject valid input.
    @Test("scan accepts an array whose header matches its storage")
    func scanAcceptsMatchingHeader() async throws {
        let idx = FloatBruteForceIndex()
        let arr = buildArray(vectors: [
            (key("a"), [1.0, 0.0, 0.0, 0.0]),
            (key("b"), [0.0, 1.0, 0.0, 0.0]),
        ])
        await idx.build(from: arr)
        let hits = try await idx.search(
            probe: payload([1.0, 0.0, 0.0, 0.0]), metric: .cosine, k: 2, filter: nil)
        #expect(hits.isEmpty == false)
    }
}
