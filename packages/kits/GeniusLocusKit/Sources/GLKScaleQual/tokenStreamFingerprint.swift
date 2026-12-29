// tokenStreamFingerprint.swift
//
// A 64-bit FNV-1a digest, and a token count, over the ordered token stream of a
// corpus content source. It is part of the glk-scale-qual driver (main.swift).

import CorpusKit
import CorpusKitWholeRecordDense
import CorpusKitProviders
import Foundation
import GeniusLocusKit
import GeniusLocusKitSchemaMigrations
import LocusKit
import PersistenceKit
import PersistenceKitSQLite

#if GLK_MIGRATION_V1_0_TO_V1_1

/// Diagnostic digest of the exact ordered token stream consumed by the
/// distributional trainers. Length prefixes make the fold unambiguous. This is
/// deliberately independent of provider math: if it differs, investigate the
/// content source/tokenizer before RI/LSA accumulation.
func tokenStreamFingerprint(
    source: any CorpusContentSource
) async throws -> (digest: String, tokenCount: Int) {
    var hash: UInt64 = 0xcbf29ce484222325
    var tokenCount = 0
    func fold(_ bytes: some Sequence<UInt8>) {
        for byte in bytes {
            hash ^= UInt64(byte)
            hash &*= 0x100000001b3
        }
    }
    func foldLength(_ value: Int) {
        var length = UInt64(value).littleEndian
        withUnsafeBytes(of: &length) { fold($0) }
    }
    for id in try await source.activeContentIDs().sorted() {
        let idBytes = Array(id.utf8)
        foldLength(idBytes.count)
        fold(idBytes)
        guard let record = try await source.record(for: id) else {
            foldLength(0)
            continue
        }
        let tokens = defaultKeywordTokens(record.text)
        foldLength(tokens.count)
        tokenCount += tokens.count
        for token in tokens {
            let bytes = Array(token.utf8)
            foldLength(bytes.count)
            fold(bytes)
        }
    }
    return (String(format: "%016llx", hash), tokenCount)
}

#endif
