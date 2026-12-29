// FloatTableScanTests.swift
//
// Float table scan (`findNearestFloat` / `findFarthestFloat` on a diskBacked
// store, or after an admission refusal): cost shape and result parity.
//
//   - Memory and allocation shape: the scan reads the table in pages and
//     scores each row from its payload bytes, so its peak heap is a page, not
//     the table, and the per-row allocation count is the storage layer's row
//     bookkeeping only. Counted with AllocProbe (a malloc hook; the Swift
//     counterpart of the Rust test target's counting allocator).
//   - Result parity: the scan returns the list the resident float index
//     returns, for all three metrics, nearest and farthest, ties included
//     (SPEC B-13), whatever the page size.
//
// The Rust twin is rust/tests/float_table_scan_tests/; test names
// correspond (R-14).
//
// Every test that reads the allocation probe is in this one `.serialized`
// suite, so two measurements never share the process-wide hook.

import Testing
import EngramLib
import PersistenceKit
import PersistenceKitSQLite
import Foundation
@testable import SynapseKit

@Suite("FloatTableScan", .serialized, .scratchDirectory)
struct FloatTableScanTests {
    static let filedAt = Date(timeIntervalSince1970: 1_700_000_000)

    static let scanModel = "scan-model"

    /// The model whose rows share the item ids of `scanModel` in the parity
    /// fixtures, so a scan that leaked across models would show.
    static let decoyModel = "decoy-model"

    @Test func floatTableScanMatchesResidentIndexOnRandomVectors() async throws {
        var rng = HNSWBuildRNG(state: 0xC0FFEE)
        let corpus = Self.buildCorpus(items: 30, duplicates: false, rng: &rng) { Self.vector(&$0, 8) }
        let probe = Self.vector(&rng, 8)
        try await assertScanMatchesResidentIndex(corpus, probe)
    }

    @Test func floatTableScanMatchesResidentIndexOnTiedVectors() async throws {
        // Small integer coordinates make many distances equal exactly, with
        // different payload bytes; the duplicated half makes more tie exactly
        // down to the payload. The order inside every tie is the payload
        // hash, then the item id (SPEC B-13).
        var rng = HNSWBuildRNG(state: 0x7135_0042)
        let corpus = Self.buildCorpus(items: 8, duplicates: true, rng: &rng) { source in
            (0..<4).map { _ in (source.unit() * 2.5).rounded() }
        }
        let probes: [[Float]] = [[1, 1, 0, 0], [0, 0, 0, 0], [2, -1, 1, 0]]
        for probe in probes {
            try await assertScanMatchesResidentIndex(corpus, probe)
        }
    }
}
