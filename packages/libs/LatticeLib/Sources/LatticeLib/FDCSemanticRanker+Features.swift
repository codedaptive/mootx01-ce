// FDCSemanticRanker+Features.swift
//
// Byte-defined ASCII tokenization and FNV-1a feature hashing (FDCSemanticRanker.swift).

import Foundation

extension FDCSemanticRanker {
    private static let fnvOffset: UInt64 = 14_695_981_039_346_656_037
    private static let fnvPrime: UInt64 = 1_099_511_628_211
    private static let maximumTokens = 256
    private static let maximumFeatures = 1_024
    private static let stopWords: Set<String> = [
        "a", "about", "an", "and", "are", "as", "at", "be", "been", "by",
        "for", "from", "has", "have", "in", "into", "is", "it", "its", "of",
        "on", "or", "that", "the", "their", "this", "to", "was", "were", "with",
    ]

    static func features(_ text: String, dimension: Int) -> [Int] {
        guard dimension > 0, dimension.nonzeroBitCount == 1 else { return [] }
        let tokens = asciiTokens(text).prefix(maximumTokens)
        var features: Set<Int> = []
        features.reserveCapacity(min(maximumFeatures, tokens.count * 8))
        var previous: [UInt8]?

        for tokenSlice in tokens {
            let token = Array(tokenSlice.utf8)
            if token == previous { continue }
            insert(prefix: "w:", value: token, dimension: dimension, into: &features)
            for length in 3...5 where token.count >= length {
                insert(prefix: "p\(length):", value: Array(token.prefix(length)),
                       dimension: dimension, into: &features)
                insert(prefix: "s\(length):", value: Array(token.suffix(length)),
                       dimension: dimension, into: &features)
            }
            if let previous {
                var bigram = previous
                bigram.append(UInt8(ascii: "|"))
                bigram.append(contentsOf: token)
                insert(prefix: "b:", value: bigram, dimension: dimension, into: &features)
            }
            previous = token
            if features.count >= maximumFeatures { break }
        }
        return features.sorted().prefix(maximumFeatures).map { $0 }
    }

    private static func asciiTokens(_ text: String) -> [String] {
        var tokens: [String] = []
        var current: [UInt8] = []
        for byte in text.utf8 {
            let value: UInt8?
            switch byte {
            case 65...90: value = byte + 32
            case 97...122, 48...57: value = byte
            default: value = nil
            }
            if let value {
                current.append(value)
            } else if !current.isEmpty {
                appendToken(current, to: &tokens)
                current.removeAll(keepingCapacity: true)
            }
        }
        if !current.isEmpty { appendToken(current, to: &tokens) }
        return tokens
    }

    private static func appendToken(_ bytes: [UInt8], to tokens: inout [String]) {
        guard let token = String(bytes: bytes, encoding: .ascii),
              !stopWords.contains(token) else { return }
        tokens.append(token)
    }

    private static func insert(
        prefix: String,
        value: [UInt8],
        dimension: Int,
        into features: inout Set<Int>
    ) {
        var bytes = Array(prefix.utf8)
        bytes.append(contentsOf: value)
        features.insert(Int(fnv1a(bytes) & UInt64(dimension - 1)))
    }

    private static func fnv1a(_ bytes: [UInt8]) -> UInt64 {
        var value = fnvOffset
        for byte in bytes {
            value ^= UInt64(byte)
            value = value &* fnvPrime
        }
        return value
    }
}
