// SwapFixture.swift
//
// Shared by SwapOutcomeTests.swift and SwapOutcomeTests+UnmovedAnswers.swift (unit).

import Foundation

/// The inputs of one swap, written into `dir`. The estate path holds the
/// plaintext original (bytes A), the encrypted copy holds bytes B, and the
/// estate has one `-wal` or `-shm` sibling per suffix given, each holding its
/// own suffix as text. Plain files stand in for the databases: the swap only
/// moves and renames bytes.
public struct SwapFixture {
    public static let originalBytes = Data("plaintext original".utf8)
    public static let copyBytes = Data("encrypted copy".utf8)

    public let original: URL
    public let encryptedCopy: URL
    /// Where the swap sidelines the original: the estate's name with
    /// `.pre-encryption` appended, beside the estate.
    public let aside: URL

    public init(in dir: URL, siblings suffixes: [String]) throws {
        original = dir.appendingPathComponent("estate.sqlite")
        encryptedCopy = dir.appendingPathComponent("estate.sqlite.encrypting")
        aside = dir.appendingPathComponent("estate.sqlite.pre-encryption")
        try Self.originalBytes.write(to: original)
        try Self.copyBytes.write(to: encryptedCopy)
        for suffix in suffixes {
            try Data("sibling \(suffix)".utf8)
                .write(to: dir.appendingPathComponent("estate.sqlite" + suffix))
        }
    }

    /// The path the swap sidelines the estate's sibling with `suffix` to.
    public func sidelined(_ suffix: String) -> String {
        aside.path + suffix
    }
}
