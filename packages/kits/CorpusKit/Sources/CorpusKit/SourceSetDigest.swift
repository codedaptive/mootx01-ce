// SourceSetDigest.swift
//
// The order-independent digest of a set of member strings.

import Crypto
import Foundation

/// Order-independent digest of a set of member strings. Each member's
/// SHA-256 is read as four big-endian 64-bit words and added word-wise
/// (wrapping, mod 2^64) into a running sum; removing a member subtracts the
/// same words. Addition commutes, so the digest depends only on which members
/// are present, never on the order they arrived, and an insert or a remove
/// costs O(1) whatever the set size. `count` is the number of members.
/// Encoded as `{"count": n, "sum": "<64 lowercase hex>"}`. Both ports read
/// `SharedVectors/source_set_digest_vectors.json`.
public struct SourceSetDigest: Codable, Sendable, Equatable {
    public private(set) var count = 0
    public private(set) var words: [UInt64] = [0, 0, 0, 0]

    public init() {}

    /// Add one member. The caller owns set semantics: inserting a member
    /// already present counts it twice.
    public mutating func insert(_ member: String) { fold(member, adding: true) }

    /// Remove one member that `insert` added.
    public mutating func remove(_ member: String) { fold(member, adding: false) }

    /// The four sum words as 64 lowercase hex characters, high word first.
    public var hex: String { words.map { String(format: "%016llx", $0) }.joined() }

    /// The revision a set publishes: the lowercase SHA-256 hex of
    /// `"<label>|<count>|<hex>"`. The label names what the set is a set of,
    /// so two sets with the same members under different labels differ.
    public func revision(label: String) -> String {
        CorpusContentDigest.digest("\(label)|\(count)|\(hex)")
    }

    private mutating func fold(_ member: String, adding: Bool) {
        let bytes = Array(SHA256.hash(data: Data(member.utf8)))
        for word in 0..<4 {
            var value: UInt64 = 0
            for byte in bytes[(word * 8)..<(word * 8 + 8)] { value = value << 8 | UInt64(byte) }
            words[word] = adding ? words[word] &+ value : words[word] &- value
        }
        count += adding ? 1 : -1
    }

    enum CodingKeys: String, CodingKey { case count, sum }
    public init(from decoder: any Decoder) throws {
        let c = try decoder.container(keyedBy: CodingKeys.self)
        count = try c.decode(Int.self, forKey: .count)
        let hex = try c.decode(String.self, forKey: .sum)
        let parsed = stride(from: 0, to: hex.count, by: 16).compactMap { offset -> UInt64? in
            let start = hex.index(hex.startIndex, offsetBy: offset)
            return UInt64(hex[start..<hex.index(start, offsetBy: 16, limitedBy: hex.endIndex)!], radix: 16)
        }
        guard hex.count == 64, parsed.count == 4 else {
            throw DecodingError.dataCorruptedError(forKey: .sum, in: c, debugDescription: "sum must be 64 hex characters")
        }
        words = parsed
    }
    public func encode(to encoder: any Encoder) throws {
        var c = encoder.container(keyedBy: CodingKeys.self)
        try c.encode(count, forKey: .count)
        try c.encode(hex, forKey: .sum)
    }
}
