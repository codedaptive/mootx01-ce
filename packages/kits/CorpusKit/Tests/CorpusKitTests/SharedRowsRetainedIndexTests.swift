// SharedRowsRetainedIndexTests.swift
//
// The partial index behind the release sweep:
// `idx_corpus_index_state_shared_rows_retained` on `corpus_index_state(content_id)`,
// declared `WHERE (operational_bitmap & 65537) = 65537`.
//
// Why it exists. A removal that left vector rows in a representation family another
// consumer still claims sets bit 16 (`indexBitSharedRowsRetained`) on the tombstone,
// and the release sweep (`sharedRowsRetainedContentIDs()`) reads every such tombstone
// once per reconcile. With no index that read scans the whole `corpus_index_state`
// table. The partial index holds only the rows whose bits match, so the sweep's cost
// follows the number of tombstones it returns. The mask 65537 is bit 0
// (`indexBitRemoved`) | bit 16 (`indexBitSharedRowsRetained`): both bits must be set,
// which is exactly what the sweep asks for.
//
// The index is only usable when the query's predicate is the index's own term. The
// sweep's predicate must therefore be one `bitmaskAll` over the 65537 mask, not two
// terms ANDed together: SQLite plans a partial index against each WHERE term on its
// own. T4 and T6 pin the single-term shape at the SQL level, on estate files, in
// Tests/Integration/CorpusKitIntegrationTests/SharedRowsRetainedIndexTests.swift.
// T7 here ties the index to the predicate value the sweep reads, so the two cannot
// drift apart.
//
// Failure modes pinned:
//   1. The layout signature carries the index line, byte for byte (T1). The mask is
//      the OR of the two bit constants, so a changed bit assignment also fails here.
//   2. The declared index carries the predicate value the sweep reads, rendered as
//      literals (T7).

import PersistenceKit
import Testing

@testable import CorpusKit

/// The index's name as the catalogue and the planner report it.
private let sharedRowsIndexName = "idx_corpus_index_state_shared_rows_retained"

/// The exact line `layoutSignatureText()` must carry for the index (T1). The
/// predicate is rendered with the column quoted and the mask as a decimal literal,
/// the same text the SQLite DDL uses.
private let expectedLayoutLine = "index=idx_corpus_index_state_shared_rows_retained "
    + "table=corpus_index_state cols=content_id unique=0 "
    + "where=(\"operational_bitmap\" & 65537) = 65537"

@Suite("Shared-rows-retained partial index")
struct SharedRowsRetainedIndexTests {

    @Test func sharedRowsIndexVersionStep() throws {
        let schema = CorpusIndexStateStore.schemaDeclaration
        #expect(schema.version == 5)
        let steps = schema.migrations.filter { $0.fromVersion == 4 && $0.toVersion == 5 }
        #expect(steps.count == 1)
        let step = try #require(steps.first)
        try #require(step.operations.count == 1)
        guard case .addIndex(let index) = step.operations[0] else {
            Issue.record("4 -> 5 must add the shared-rows index")
            return
        }
        #expect(index.name == sharedRowsIndexName)
        #expect(index.table == "corpus_index_state")
        #expect(index.columns == ["content_id"])
        #expect(try index.predicateSQL() == "(\"operational_bitmap\" & 65537) = 65537")
    }

    @Test("T1: the layout signature carries the index line with its predicate")
    func layoutSignatureCarriesIndexLine() {
        // The bit composition is pinned first: the index's mask is bit 0 | bit 16.
        #expect((indexBitRemoved | indexBitSharedRowsRetained) == 65537)

        // The signature is one line per structure. Match whole lines, not substrings,
        // so a line that merely contains the expected text cannot pass.
        let lines = CorpusIndexStateStore.schemaDeclaration.layoutSignatureText()
            .split(separator: "\n")
            .map(String.init)
        #expect(lines.contains(expectedLayoutLine),
                "index lines in the signature: \(lines.filter { $0.contains(sharedRowsIndexName) })")
    }

    @Test("T7: the declared index carries the sweep's predicate value, rendered as literals")
    func declaredIndexCarriesSweepPredicate() throws {
        let declared = try #require(
            CorpusIndexStateStore.schemaDeclaration.indices.first { $0.name == sharedRowsIndexName },
            "no index named \(sharedRowsIndexName) in the declaration")
        #expect(try declared.predicateSQL() == CorpusIndexStateStore.sharedRowsRetainedPredicate.literalSQL())
    }
}
