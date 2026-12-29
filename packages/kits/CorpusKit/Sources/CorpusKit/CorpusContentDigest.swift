// CorpusContentDigest.swift
//
// The deterministic, cross-port content digest (lowercase SHA-256 hex).

import Foundation
import Crypto

/// Deterministic content digest — lowercase SHA-256 hex over UTF-8 text.
/// Cross-port identical.
public enum CorpusContentDigest {
    public static func digest(_ text: String) -> String {
        digest(Data(text.utf8))
    }

    /// Digest of raw bytes — the basis-generation anchor (lowercase SHA-256
    /// hex of a serialized basis blob).
    public static func digest(_ data: Data) -> String {
        hex(SHA256.hash(data: data))
    }

    /// Digest of raw bytes held in an array, without copying them into `Data`.
    public static func digest(_ bytes: [UInt8]) -> String {
        hex(SHA256.hash(data: bytes))
    }

    /// The 32 digest bytes as 64 lowercase hex characters, written from a
    /// table: the same text `String(format: "%02x")` per byte produced, at a
    /// fraction of its cost (a container-centroid rebuild takes millions of
    /// digests, and the per-byte formatter was a third of its time).
    private static func hex(_ digest: SHA256.Digest) -> String {
        let table: [UInt8] = Array("0123456789abcdef".utf8)
        var out = [UInt8](repeating: 0, count: 64)
        var i = 0
        for byte in digest {
            out[i] = table[Int(byte >> 4)]; out[i + 1] = table[Int(byte & 0x0f)]; i += 2
        }
        return String(decoding: out, as: UTF8.self)
    }
}
