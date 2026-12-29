// CorpusTermDictionaryResidueTests fixtures shared by the split files of the suite declared in CorpusTermDictionaryResidueTests.swift.

import CorpusKitTestSupport
import Foundation
import PersistenceKit
import PersistenceKitSQLite
import Testing
@testable import CorpusKit
import CorpusKitProviders

extension CorpusTermDictionaryResidueTests {
    // MARK: - Nonce token
    /// A unique alphabetic compound token that appears ONLY in content A.
    /// One neighbor gives RI a non-zero context vector for the v4 dictionary.
    static let nonceToken = "zxqvnoceresidterm"

    static let textA = "\(nonceToken) researchers"

    /// Content B: no mention of the nonce token, with its own RI co-occurrence.
    static let textB = "bioluminescence organisms"

    static let t1 = Date(timeIntervalSinceReferenceDate: 3_000_000)

    static let t2 = Date(timeIntervalSinceReferenceDate: 3_100_000)

    // MARK: - Row-level query helpers
    /// The RI model integer and bitmask.
    /// modelRegistry["random-indexing-v1"] == 0, so bit = 1 << 0 = 1.
    static let riModelInt: Int64 = 0

    static let riModelBit: Int64 = Int64(1) << riModelInt

    /// All corpus_provider_term_dictionary rows for `term`.
    static func termDictRows(
        _ term: String, storage: any Storage
    ) async throws -> [StorageRow] {
        let all = try await storage.rowStore.query(
            table: "corpus_provider_term_dictionary",
            where: .isTrue, orderBy: [], limit: nil, offset: nil)
        return all.filter {
            guard case let .text(t) = $0["term"] ?? .null else { return false }
            return t == term
        }
    }

    /// All corpus_provider_term_payload rows whose term_id matches one of
    /// `dictRows` AND whose model_id is the RI model integer.
    static func termPayloadRows(
        dictRows: [StorageRow], storage: any Storage
    ) async throws -> [StorageRow] {
        guard !dictRows.isEmpty else { return [] }
        let termIDs: Set<Int64> = Set(dictRows.compactMap {
            guard case let .int(id) = $0["term_id"] ?? .null else { return nil }
            return id
        })
        let all = try await storage.rowStore.query(
            table: "corpus_provider_term_payload",
            where: .isTrue, orderBy: [], limit: nil, offset: nil)
        return all.filter {
            guard case let .int(model) = $0["model_id"] ?? .null,
                  case let .int(id) = $0["term_id"] ?? .null
            else { return false }
            return model == riModelInt && termIDs.contains(id)
        }
    }
}
