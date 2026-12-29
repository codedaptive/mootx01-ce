// InvertedIndexConformanceTests fixtures shared by the split files of the suite declared in InvertedIndexTests.swift.

import Testing
import Foundation
import SubstrateTypes
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitInMemory
@testable import CorpusKit
import CorpusKitProviders
import CorpusKitTestSupport

extension InvertedIndexConformanceTests {
    /// A query where every term gets queryWeight = QUANT_SCALE (100).
    static func bm25Query(_ termIDs: [UInt32]) -> [(termID: UInt32, queryWeight: Int32)] {
        termIDs.map { (termID: $0, queryWeight: invertedIndexQuantScale) }
    }

    // MARK: - Helpers

    /// Build an inverted index from pre-quantized postings (already integers).
    /// Used for SPARSE-1..2 and SPARSE-4 where impacts are given directly.
    func buildIndexFromRawPostings(
        _ rawPostings: [UInt32: [(String, Int32)]],
        numDocs: Int = 4
    ) -> InvertedIndex {
        var postings = [UInt32: [ImpactPosting]]()
        for (termID, pairs) in rawPostings {
            postings[termID] = pairs.map { ImpactPosting(itemID: $0.0, impact: $0.1) }
        }
        return InvertedIndex(postings: postings, numDocs: numDocs)
    }
}
