// A fixed in-memory content source for the dense-text suites (unit
// DenseTextExcludesFactsTests, integration DenseTextDrainTests).
import Foundation
import CorpusKit

public actor DenseTestSource: CorpusContentSource {
    private let records: [String: CorpusContentRecord]

    public init(_ records: [CorpusContentRecord]) {
        self.records = Dictionary(uniqueKeysWithValues: records.map { ($0.id, $0) })
    }

    public func record(for id: CorpusContentID) async throws -> CorpusContentRecord? { records[id] }
    public func activeContentIDs() async throws -> [CorpusContentID] { records.keys.sorted() }
    public func changes(since cursor: String?, limit: Int) async throws -> CorpusContentChangeBatch { .empty }
}
