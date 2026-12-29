// PassageProduction.swift
// Standalone passage ranges and keys; present only in StandalonePassages builds.
#if CORPUSKIT_STANDALONE_PASSAGES
import EngramLib
import Foundation
import MootProductIdentity
import IntellectusLib
import OSLog
import PersistenceKit
import PersistenceKitSQLite
import QueueKit
import SubstrateTypes
import SynapseKit
import Synchronization

// MARK: - Standalone passage production

/// Deterministic token-budgeted passage ranges over UTF-8 text.
///
/// Token boundaries follow the SAME alphanumeric-run rule as
/// `defaultKeywordTokens` (runs of Unicode-alphabetic + ASCII-digit
/// scalars), computed WITHOUT lowercasing so byte offsets refer to the
/// original text. Passages use a configurable sliding token window; each
/// range spans from its first token's start byte through its last token's
/// end byte.
enum PassageProduction {
    static func passageRanges(
        text: String, windowTokens: Int, overlapTokens: Int
    ) -> [(utf8Start: Int, utf8Length: Int)] {
        precondition(windowTokens > 0)
        precondition(overlapTokens >= 0 && overlapTokens < windowTokens)
        // Token byte ranges under the alphanumeric-run rule.
        var tokenRanges: [(start: Int, end: Int)] = []
        var offset = 0
        var runStart: Int? = nil
        for scalar in text.unicodeScalars {
            let width = UTF8.width(scalar)
            let isToken = scalar.properties.isAlphabetic
                || (scalar.value >= 0x30 && scalar.value <= 0x39)
            if isToken {
                if runStart == nil { runStart = offset }
            } else if let start = runStart {
                tokenRanges.append((start, offset))
                runStart = nil
            }
            offset += width
        }
        if let start = runStart { tokenRanges.append((start, offset)) }

        var out: [(utf8Start: Int, utf8Length: Int)] = []
        var index = 0
        while index < tokenRanges.count {
            let windowEnd = min(index + windowTokens, tokenRanges.count)
            let first = tokenRanges[index]
            let last = tokenRanges[windowEnd - 1]
            out.append((utf8Start: first.start, utf8Length: last.end - first.start))
            if windowEnd == tokenRanges.count { break }
            index += windowTokens - overlapTokens
        }
        return out
    }

    /// Field separator inside passage keys — cannot appear in validated
    /// content IDs.
    static let keySeparator = IndexUnitIdentity.reservedSeparator

    /// The deterministic passage key: contentID␟revision␟start␟length.
    static func passageKey(
        contentID: CorpusContentID, revision: Int64, utf8Start: Int, utf8Length: Int
    ) -> String {
        "\(contentID)\(keySeparator)\(revision)\(keySeparator)\(utf8Start)\(keySeparator)\(utf8Length)"
    }

}
#endif
