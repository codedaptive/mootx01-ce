// BM25IndexRoutingTests fixtures: the helpers, fakes and fixtures its test files share.

import Testing
import Foundation
import SubstrateTypes
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitInMemory
@testable import CorpusKit
import CorpusKitProviders
import CorpusKitTestSupport

extension BM25IndexRoutingTests {
    func makeIndex() -> BM25Index {
        BM25Index(tokenizer: DeterministicTokenizer())
    }

    func makeChunk(_ text: String, _ id: UUID = UUID()) -> Chunk {
        Chunk(
            id: id,
            sourceID: "doc",
            startOffset: 0,
            length: text.count,
            text: text,
            hlc: HLC(physicalTime: 1, logicalCount: 0, nodeID: 1)
        )
    }

    func tokens(_ text: String) -> [String] {
        DeterministicTokenizer().keywordTokens(text)
    }
}
