// RawKeyLiteralTests.swift
//
// `rawKeyLiteral(forKeyHex:)` turns a key hex string into the quoted SQL literal
// that `PRAGMA key` and `ATTACH ... KEY` take: `"x'<keyHex>'"`. The double quotes
// are part of the returned text, and the hex keeps the case it was given, because
// SQLCipher reads the hex case-insensitively. The literal is written into a
// statement, so the function accepts only the form `keyHex(_:)` produces for a
// 32-byte key: exactly 64 ASCII hex digits, either case. Any other text is refused
// with `sqlite(step: "keying", ...)` and the fixed detail `openRaw` gives, which
// never echoes the input. A quote, a space, a NUL, a non-ASCII digit or a key of
// the wrong length therefore cannot reach the statement.
//
// The rule is checked on UTF-8 bytes, not on Characters. A fullwidth digit, an
// Arabic-Indic digit, or a digit followed by a combining mark is a Character that
// can look like a hex digit, and a Character-based check could admit it. Each of
// those is refused here.
//
// These tests pin the refusal of eleven malformed inputs with the keying error
// and no echo of the input, and the wrapping of three valid forms (lowercase,
// uppercase, and `keyHex(_:)` output) with the case preserved.
// Default lane: unfenced.

import Foundation
import Testing
@testable import EstateEncryption
import EstateEncryptionTestSupport

private typealias Migrator = EstateEncryptionMigrator

/// The error `rawKeyLiteral(forKeyHex:)` must throw for a keyHex that is not 64
/// hex characters. The detail is the fixed text `openRaw` gives, so the error
/// never echoes the key.
private func rawKeyLiteralRefusal() -> Migrator.MigrationError {
    .sqlite(step: "keying", detail: "the key is not a 32-byte raw key")
}

/// The first `length` characters of 80 lowercase hex characters, so the caller
/// gets a valid hex run of any length up to 80.
private func hexRun(length: Int) -> String {
    String(String(repeating: "0123456789abcdef", count: 5).prefix(length))
}

/// The error `rawKeyLiteral(forKeyHex:)` throws for this keyHex, or nil when it
/// returns. The error is returned as `any Error` so a test sees whatever was
/// thrown, even a type other than `MigrationError`.
private func thrownByRawKeyLiteral(_ keyHex: String) -> (any Error)? {
    do {
        _ = try Migrator.rawKeyLiteral(forKeyHex: keyHex)
        return nil
    } catch {
        return error
    }
}

/// Inputs that `rawKeyLiteral(forKeyHex:)` must refuse. Each one breaks the rule
/// (exactly 64 ASCII hex bytes) in a different way: the empty string, the wrong
/// length, non-hex letters, quote and space injection, a NUL, and Unicode digits
/// or combining marks that a Character-based check could mistake for hex.
private func refusedKeyHexes() -> [String] {
    [
        // The empty key: nothing to wrap, and nothing to echo.
        "",
        // 63 hex digits: one short of a 32-byte key.
        hexRun(length: 63),
        // 65 hex digits: one over a 32-byte key.
        hexRun(length: 65),
        // 64 non-hex ASCII letters: the length is right, only the character rule refuses it.
        String(repeating: "g", count: 64),
        // 63 hex digits and a single quote: the quote would close the `x'...'` literal early.
        hexRun(length: 63) + "'",
        // 62 hex digits, a single quote and a double quote: an injection that
        // ends the literal and the surrounding quoting.
        hexRun(length: 62) + "'\"",
        // 64 fullwidth digit zeros (U+FF10): 64 Characters, 192 UTF-8 bytes.
        String(repeating: "\u{FF10}", count: 64),
        // 32 pairs of `0` and a combining acute accent (U+0301): 64 scalars and
        // 32 Characters, 96 UTF-8 bytes. The mark is joined to its digit, so a
        // Character count would not see the extra scalars.
        String(repeating: "0\u{0301}", count: 32),
        // 64 hex digits with the first replaced by the Arabic-Indic zero (U+0660),
        // which looks like `0` but is not an ASCII hex digit.
        "\u{0660}" + String(hexRun(length: 64).dropFirst()),
        // 63 hex digits and a space: whitespace is not a hex digit.
        hexRun(length: 63) + " ",
        // 63 hex digits and a NUL: SQLite reads a statement only up to a NUL, so
        // a NUL would cut the literal short.
        hexRun(length: 63) + "\u{0}",
    ]
}

/// Inputs that `rawKeyLiteral(forKeyHex:)` must accept: the lowercase run, its
/// uppercase form, and the lowercase output of `keyHex(_:)` for a 32-byte key.
/// The uppercase form proves that the case is preserved, not normalised.
private func acceptedKeyHexes() -> [String] {
    let lower = String(repeating: "0123456789abcdef", count: 4)
    return [
        lower,
        lower.uppercased(),
        Migrator.keyHex(Data(repeating: 0xAB, count: 32)),
    ]
}

/// Refusal of every malformed keyHex, and wrapping of every valid one. A refusal
/// happens before any output is built, so the input never reaches a statement.
@Suite("rawKeyLiteral keyHex refusal and wrapping")
struct RawKeyLiteralTests {

    /// Each malformed input throws the keying error, the same one `openRaw`
    /// gives. For a non-empty input, the error text must not contain the input,
    /// so a refusal never echoes the text it refused.
    @Test(arguments: refusedKeyHexes())
    func malformedKeyHexIsRefusedWithTheKeyingErrorAndNotEchoed(keyHex: String) {
        let thrown = thrownByRawKeyLiteral(keyHex)
        let scalars = keyHex.unicodeScalars.map { String($0.value, radix: 16) }
        #expect(
            thrown as? Migrator.MigrationError == rawKeyLiteralRefusal(),
            "keyHex scalars \(scalars): thrown \(describeThrown(thrown))")

        if !keyHex.isEmpty {
            let text = describeThrown(thrown)
            #expect(!text.contains(keyHex), "the error text echoes the refused input: \(text)")
        }
    }

    /// Each valid form returns `"x'<keyHex>'"`: the double quotes are part of the
    /// returned string, and the hex is the input unchanged, with its case kept.
    /// The test premise checks that the input is 64 bytes, so the form is the
    /// full 32-byte key.
    @Test(arguments: acceptedKeyHexes())
    func validKeyHexIsWrappedInQuotedRawKeyLiteralWithCasePreserved(keyHex: String) throws {
        #expect(
            keyHex.utf8.count == 64,
            "test premise: keyHex is 64 bytes, got \(keyHex.utf8.count)")

        let literal = try Migrator.rawKeyLiteral(forKeyHex: keyHex)
        #expect(literal == "\"x'\(keyHex)'\"", "literal: \(literal)")
    }
}
