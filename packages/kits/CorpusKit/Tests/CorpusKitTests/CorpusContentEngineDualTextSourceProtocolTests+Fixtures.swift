// CorpusContentEngineDualTextSourceProtocolTests fixtures: the helpers, fakes and fixtures its test files share.

import Foundation
import Testing
@testable import CorpusKit
import CorpusKitTestSupport

extension CorpusContentEngineDualTextSourceProtocolTests {
    /// Minimal content source whose records carry optional dense texts.
    actor DualTextInMemorySource: CorpusContentSource {
        private var records: [String: CorpusContentRecord] = [:]
        private var changeSeq: Int = 0
        private var changes: [(CorpusContentChange, Int)] = []

        func put(id: String, text: String, denseCompositionText: String?) {
            let digest = CorpusContentDigest.digest(text)
            let rev: Int64
            if let existing = records[id] {
                rev = existing.revision + 1
            } else {
                rev = 1
            }
            let record = CorpusContentRecord(
                id: id, revision: rev, digest: digest, text: text,
                filedAt: Date(timeIntervalSince1970: 1_000),
                denseCompositionText: denseCompositionText)
            records[id] = record
            changeSeq += 1
            changes.append((.upsert(id: id, revision: rev, digest: digest), changeSeq))
        }

        func record(for id: CorpusContentID) async throws -> CorpusContentRecord? {
            records[id]
        }

        func changes(
            since cursor: String?, limit: Int
        ) async throws -> CorpusContentChangeBatch {
            let after = cursor.flatMap(Int.init) ?? 0
            let page = changes.filter { $0.1 > after }.prefix(limit)
            guard !page.isEmpty else { return .empty }
            let lastSeq = page.last!.1
            return CorpusContentChangeBatch(
                changes: page.map(\.0),
                nextCursor: String(lastSeq))
        }

        func activeContentIDs() async throws -> [CorpusContentID] {
            records.keys.sorted()
        }
    }

    func makeEngine(
        source: any CorpusContentSource
    ) async throws -> CorpusContentEngine {
        let storage = try makeScratchStorage()
        // CorpusContentConfiguration.init throws when the mode/indexUnit
        // combination is invalid — standalone+wholeContent is always valid.
        let config = try CorpusContentConfiguration(mode: .standalone, indexUnit: .wholeContent)
        try await migrateStandaloneProfile(storage)
        return try await CorpusContentEngine(
            storage: storage, configuration: config, source: source,
            models: [.default])
    }
}
