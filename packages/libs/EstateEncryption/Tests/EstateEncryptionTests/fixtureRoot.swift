// fixtureRoot.swift
//
// The committed encrypted-format fixture directory, and the reader of its inputs, shared by
// EncryptedFormatFixtureGeneration and EncryptedFormatFixtureTests. The root is found by
// #filePath, so this file stays in Tests/EstateEncryptionTests (not the support target) to
// keep that depth, and its declarations are internal to this test target.

import Foundation
import Testing

/// The committed fixture directory. This file sits three components below the zone root
/// (Tests/EstateEncryptionTests/<file>), so three parent steps reach the root.
let fixtureRoot: URL = URL(fileURLWithPath: #filePath)
    .deletingLastPathComponent()
    .deletingLastPathComponent()
    .deletingLastPathComponent()
    .appendingPathComponent("conformance/fixtures/encrypted-format", isDirectory: true)

/// The committed inputs every check and the generator read.
struct FixtureInputs {
    /// `source.sql`, run as one batch to build the plaintext estate.
    let sourceSQL: String
    /// The content queries in file order, with empty lines and `--` comment lines removed. Each is
    /// kept exactly as written, because it is the first line of its rendered section.
    let queries: [String]
    /// `expected-content.txt`, compared byte for byte.
    let expectedContent: Data
    /// `key.hex` as written: 64 hex digits, surrounding whitespace removed.
    let keyHexText: String
    /// The 32 bytes that `keyHexText` decodes to, the key `verifyEncryptedCopy` takes.
    let key: Data
}

/// Reads the committed inputs. A missing input throws, which fails the calling check.
func loadInputs() throws -> FixtureInputs {
    let sourceSQL = try String(
        contentsOf: fixtureRoot.appendingPathComponent("source.sql"), encoding: .utf8)
    let queryText = try String(
        contentsOf: fixtureRoot.appendingPathComponent("content-queries.sql"), encoding: .utf8)
    let expectedContent = try Data(
        contentsOf: fixtureRoot.appendingPathComponent("expected-content.txt"))
    let keyHexText = try String(
        contentsOf: fixtureRoot.appendingPathComponent("key.hex"), encoding: .utf8
    ).trimmingCharacters(in: .whitespacesAndNewlines)
    return FixtureInputs(
        sourceSQL: sourceSQL,
        queries: contentQueries(queryText),
        expectedContent: expectedContent,
        keyHexText: keyHexText,
        key: try keyData(fromHex: keyHexText))
}

/// The content queries: one per line, with empty lines and lines starting `--` skipped.
private func contentQueries(_ text: String) -> [String] {
    text.components(separatedBy: "\n").filter { line in
        let trimmed = line.trimmingCharacters(in: .whitespaces)
        return !trimmed.isEmpty && !trimmed.hasPrefix("--")
    }
}

/// The bytes of a hex string of 64 digits. Two digits make one byte, so the result is 32 bytes.
private func keyData(fromHex hex: String) throws -> Data {
    let digits = Array(hex.utf8)
    try #require(digits.count == 64, "key.hex must hold 64 hex digits, found \(digits.count)")
    var bytes = Data()
    for index in stride(from: 0, to: digits.count, by: 2) {
        let pair = String(decoding: digits[index ..< index + 2], as: UTF8.self)
        let byte = try #require(UInt8(pair, radix: 16), "key.hex holds a character that is not hex")
        bytes.append(byte)
    }
    return bytes
}
