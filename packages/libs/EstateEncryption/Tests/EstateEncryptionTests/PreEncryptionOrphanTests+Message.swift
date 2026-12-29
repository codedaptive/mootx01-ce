// PreEncryptionOrphanTests+Message.swift
//
// The R-93 pre-encryption orphan guard: T10, the refusal message is pinned and carries no
// key material, and T11, refusals compare by their recovery path.
//
// Runs in the default lane. The file is not behind MOOTX01_HARNESS_KEYFILE:
//
//   make test-one DIR=packages/libs/EstateEncryption SWIFT_TEST_ARGS="--filter PreEncryptionOrphanTests"
//
// Every guard test works in a fresh temporary directory and removes it on exit.

import Foundation
import Testing
@testable import EstateEncryption
import EstateEncryptionTestSupport

private typealias Migrator = EstateEncryptionMigrator
private typealias MigrationError = EstateEncryptionMigrator.MigrationError

/// A 32-byte test key, planted as `db.key` in T10's directory. The bytes are fixed so the test
/// is deterministic. The check never reads the key, so its content only matters for the
/// assertions that it stays out of the message.
private let testKey = Data((0..<32).map { UInt8(truncatingIfNeeded: $0 &* 37 &+ 91) })

/// True when `text` holds `length` or more ASCII hex digits in a row. Used to show that
/// a message carries no run of key-length hex.
private func hasHexRun(_ text: String, atLeast length: Int) -> Bool {
    let hexDigits = Set("0123456789abcdefABCDEF".unicodeScalars)
    var run = 0
    for scalar in text.unicodeScalars {
        run = hexDigits.contains(scalar) ? run + 1 : 0
        if run >= length {
            return true
        }
    }
    return false
}

/// True when `needle` occurs as one contiguous run inside `haystack`.
private func containsRun(_ needle: [UInt8], in haystack: [UInt8]) -> Bool {
    guard !needle.isEmpty, needle.count <= haystack.count else {
        return false
    }
    for start in 0...(haystack.count - needle.count)
    where Array(haystack[start..<(start + needle.count)]) == needle {
        return true
    }
    return false
}

/// Lowercase hex of `bytes`, two digits per byte.
private func hexText(_ bytes: Data) -> String {
    bytes.map { String(format: "%02x", Int($0)) }.joined()
}

extension PreEncryptionOrphanTests {

    /// T10: the message is pinned and carries no key material. First the pinned literal is
    /// checked against a refusal built from a fixed recovery path. Then the real T1-style
    /// refusal is checked: its message holds the recovery path, no run of 64 hex digits, no
    /// `x'` key literal, and neither the hex nor the raw bytes of the 32-byte `db.key` that
    /// sits in the same directory.
    @Test("T10: the message is pinned and carries no key material")
    func t10MessageIsPinnedAndKeyless() throws {
        let pinned: (String) -> String = { recovery in
            "the estate file is missing and \(recovery) holds the estate as it was before encryption. MOOTx01 will not create a new estate in its place. Nothing was written. Rename \(recovery) back to the estate's own name, without the .pre-encryption suffix, then start again."
        }
        #expect(
            MigrationError.preEncryptionOrphan(recovery: "/x/estate.sqlite.pre-encryption").description
                == pinned("/x/estate.sqlite.pre-encryption"))

        let dir = try makeScratchDirectory()
        defer { try? FileManager.default.removeItem(at: dir) }
        try plant(plaintextHead, asideName, in: dir)
        try plant(testKey, "db.key", in: dir)

        let error = #expect(throws: MigrationError.self) {
            try Migrator.checkPreEncryptionOrphan(at: estate(in: dir))
        }
        guard let refusal = error else {
            Issue.record("expected a refusal, the check returned without throwing")
            return
        }
        let message = refusal.description
        #expect(
            message == pinned(asidePath(in: dir)),
            "the message must be the pinned line with the aside interpolated")
        #expect(!message.contains("\n"), "the message must be one line")
        #expect(message.contains(asidePath(in: dir)), "the message names the recovery file")
        #expect(!message.contains("x'"), "no x'...' key literal in the message")
        #expect(!hasHexRun(message, atLeast: 64), "no run of 64 hex digits in the message")
        #expect(!message.lowercased().contains(hexText(testKey)), "the key's hex is not in the message")
        #expect(
            !containsRun(Array(testKey), in: Array(message.utf8)),
            "the key's raw bytes are not in the message")
    }

    /// T11: refusals compare by the recovery path alone. Two refusals with one path are equal,
    /// a different path is not equal, and a refusal is never equal to a different case that
    /// carries the same path text.
    @Test("T11: refusals compare by recovery path and never equal another case")
    func t11RefusalsAreEquatable() {
        let path = "/x/estate.sqlite.pre-encryption"
        let first = MigrationError.preEncryptionOrphan(recovery: path)
        #expect(first == MigrationError.preEncryptionOrphan(recovery: path))
        #expect(first != MigrationError.preEncryptionOrphan(recovery: "/y/estate.sqlite.pre-encryption"))
        #expect(first != MigrationError.sourceNotPlaintext(path: path))
    }
}
