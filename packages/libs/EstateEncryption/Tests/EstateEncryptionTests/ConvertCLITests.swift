// ConvertCLITests.swift
//
// The `EstateEncryptionConvert` executable (Examples/EstateEncryptionConvert/main.swift), the
// Swift twin of the Rust `convert` example (rust/examples/convert.rs). The Rust tests of the same
// vectors are rust/tests/convert_cli.rs. These tests run the built binary as a child process, so a
// trap, a wrong exit status or a stray stdout byte is seen the way a caller of the CLI sees it.
//
// The CLI has two modes, chosen by the argument count and the first argument:
//
//   - `--verify <db> <key-hex>` (exactly three arguments, the first literally `--verify`) checks an
//     existing estate and prints its counts. It never writes the database.
//   - `<source> <dest> <key-hex>` (exactly three arguments) exports the source to a new destination,
//     then prints the destination's counts.
//
// Any other argument count is a usage error. The key is checked first in both modes: 64 bytes of
// ASCII hex digits, compared byte for byte, before any file is touched. Exit status: 0 for success,
// 1 for an export or verify failure after a valid key, 2 for a usage error or a malformed key.
//
// Every argument is passed as raw bytes, so a non-UTF-8 key reaches the binary unchanged. The key
// text must not appear on stdout or stderr in any mode.
//
// Run with `make build-one DIR=packages/libs/EstateEncryption` to build the binary, or with
// `make test-one DIR=packages/libs/EstateEncryption SWIFT_TEST_ARGS="--filter ConvertCLI"`. The test
// target depends on the executable target, so a `swift test` run builds the binary too. A missing
// binary fails the test and names the make target to run. It never skips.

import Foundation
import Testing
@testable import EstateEncryption
import EstateEncryptionTestSupport

private typealias Migrator = EstateEncryptionMigrator

/// Breaches of a refused key: exit 2, the fixed stderr line exactly, empty stdout, and no
/// destination created at `dest`.
private func refusalBreaches(_ label: String, _ run: ConvertRun, dest: URL) -> [String] {
    var breaches = outcomeBreaches(label, run, exit: badArgumentExit, stdout: "", stderr: refusalLine)
    if entryExists(dest.path) {
        breaches.append("\(label): destination \(dest.path) was created")
    }
    return breaches
}

/// Breaches of the success contract for one convert run: exit 0, stdout exactly the counts line
/// for `expected`, stderr empty, and the destination is ciphertext that opens with
/// `verifyKeyHex` and holds `expected`.
private func successBreaches(
    _ label: String,
    _ run: ConvertRun,
    dest: URL,
    verifyKeyHex: String,
    expected: Migrator.VerificationCounts
) -> [String] {
    var breaches = outcomeBreaches(label, run, exit: 0, stdout: "\(expected)\n", stderr: "")
    // Only an existing ciphertext file is opened. verificationCounts opens with SQLITE_OPEN_CREATE,
    // so asking it about a destination that was never written would create an empty file there.
    guard Migrator.detectEstateFileState(at: dest) == .ciphertext else {
        breaches.append("\(label): the destination is not ciphertext")
        return breaches
    }
    do {
        let held = try Migrator.verificationCounts(atPath: dest.path, keyHex: verifyKeyHex)
        if held != expected {
            breaches.append("\(label): the destination holds \(held), want \(expected)")
        }
    } catch {
        breaches.append("\(label): the destination does not open with the key: \(error)")
    }
    return breaches
}

/// Refuses each vector against its own numbered destination and gathers every breach. Separate
/// destinations mean one vector's breach cannot hide another's.
private func refuseAll(in dir: URL, source: URL, _ vectors: [KeyVector]) throws -> [String] {
    var breaches: [String] = []
    for (i, vector) in vectors.enumerated() {
        let dest = dir.appendingPathComponent("refused-\(i).sqlite")
        let run = try runConvert([raw(source.path), raw(dest.path), vector.key])
        breaches += refusalBreaches(vector.label, run, dest: dest)
    }
    return breaches
}

/// The argument count and first-argument rules, one suite for the whole CLI.
@Suite("Convert CLI")
struct ConvertCLITests {

    // MARK: - Binary location

    /// Pins the missing-binary failure text on a path that does not exist. The text names the
    /// make target that builds the binary, so a caller who sees the failure knows what to run.
    @Test func aMissingBinaryMessageNamesTheMakeTarget() {
        let bin = URL(fileURLWithPath: "/nonexistent/.build/debug/EstateEncryptionConvert")
        #expect(!FileManager.default.fileExists(atPath: bin.path), "the fixture path must not exist")
        #expect(
            missingBinaryMessage(bin)
                == "convert binary not built at /nonexistent/.build/debug/EstateEncryptionConvert; "
                + "run `make build-one DIR=packages/libs/EstateEncryption` first; "
                + "the tests do not build it")
    }

    // MARK: - Key refusals (convert mode)

    /// A key of no bytes is refused with the fixed line. It is the shortest malformed key, and the
    /// refusal must come before any export runs.
    @Test func refusesAnEmptyKey() throws {
        try withScratch("refuses-empty") { dir in
            let source = try plaintextSource(in: dir)
            let breaches = try refuseAll(in: dir, source: source, [KeyVector("empty key", "")])
            expectNoBreaches(breaches)
        }
    }

    /// Odd-length keys are refused whatever their length: 1, 63 and 65 digits each exit 2 with the
    /// fixed line. An odd length must not slice past the end of the key, so the run must not trap.
    @Test func refusesOddLengthKeys() throws {
        try withScratch("refuses-odd") { dir in
            let source = try plaintextSource(in: dir)
            let breaches = try refuseAll(in: dir, source: source, [
                KeyVector("1 char 'a'", "a"),
                KeyVector("63 chars 'a'", String(repeating: "a", count: 63)),
                KeyVector("65 chars 'a'", String(repeating: "a", count: 65)),
            ])
            expectNoBreaches(breaches)
        }
    }

    /// Even-length keys that are not 64 digits are refused: a 2-digit key is short, a 62-digit key
    /// is one pair short, and 66- and 128-digit keys are long. The fixed line and the absent
    /// destination show that each refusal is the key check's, not a failure of the export.
    @Test func refusesEvenLengthKeysOfTheWrongSize() throws {
        try withScratch("refuses-wrong-size") { dir in
            let source = try plaintextSource(in: dir)
            let breaches = try refuseAll(in: dir, source: source, [
                KeyVector("2 chars 'ab'", "ab"),
                KeyVector("62 chars 'a'", String(repeating: "a", count: 62)),
                KeyVector("66 chars 'a'", String(repeating: "a", count: 66)),
                KeyVector("128 chars 'a'", String(repeating: "a", count: 128)),
            ])
            expectNoBreaches(breaches)
        }
    }

    /// A 64-character key whose last character is not a hex digit is refused. Only the final
    /// character is bad, so a check that inspects the first pairs alone, or one that checks only
    /// the length, would pass it. The table covers `z`, `g`, `+`, `-` and a space.
    @Test func refusesA64CharKeyWithANonHexFinalCharacter() throws {
        try withScratch("refuses-non-hex-final") { dir in
            let source = try plaintextSource(in: dir)
            let vectors = ["z", "g", "+", "-", " "].map { last in
                KeyVector("last char \(last.debugDescription)", String(repeating: "a", count: 63) + last)
            }
            let breaches = try refuseAll(in: dir, source: source, vectors)
            expectNoBreaches(breaches)
        }
    }

    /// Keys of 64 bytes that are not 64 ASCII hex digits are refused. `é` is two bytes and not a
    /// hex digit. Both keys are 64 bytes long, so a length check in bytes admits them, and only the
    /// digit check refuses them.
    @Test func refusesMultibyteKeysOf64Bytes() throws {
        try withScratch("refuses-multibyte") { dir in
            let source = try plaintextSource(in: dir)
            let breaches = try refuseAll(in: dir, source: source, [
                KeyVector("64 bytes, é x32", String(repeating: "é", count: 32)),
                KeyVector("64 bytes, é x31 then 00", String(repeating: "é", count: 31) + "00"),
            ])
            expectNoBreaches(breaches)
        }
    }

    /// A key argument that is not valid UTF-8 is refused with the fixed line. The argument reaches
    /// the binary as raw bytes. The vectors are all 0xFF; 0xFF then 63 'a' (the contract's example);
    /// and 62 hex digits before 0xFF 0xFE, so only the trailing bytes make it invalid.
    @Test func refusesANonUTF8KeyArgument() throws {
        try withScratch("refuses-non-utf8") { dir in
            let source = try plaintextSource(in: dir)
            var hexThenBytes = [UInt8](repeating: UInt8(ascii: "a"), count: 62)
            hexThenBytes += [0xff, 0xfe]
            let breaches = try refuseAll(in: dir, source: source, [
                KeyVector("64 bytes of 0xFF", bytes: [UInt8](repeating: 0xff, count: 64)),
                KeyVector("0xFF then 63 'a'", bytes: [0xff] + [UInt8](repeating: UInt8(ascii: "a"), count: 63)),
                KeyVector("62 hex digits then 0xFF 0xFE", bytes: hexThenBytes),
            ])
            expectNoBreaches(breaches)
        }
    }

    // MARK: - Convert success

    /// The success path. A valid 64-digit key exports the source, exits 0 with the counts line on
    /// stdout and nothing on stderr, and leaves an encrypted destination that opens with the key and
    /// holds the source's counts. The counts differ per table, so a swapped or dropped table cannot
    /// match by accident.
    @Test func aValidKeyExportsAndPrintsTheDestinationCounts() throws {
        try withScratch("success") { dir in
            let rows = [7, 3, 5, 11]
            let source = try plaintextSource(in: dir, rows: rows)
            let dest = dir.appendingPathComponent("dest.sqlite")

            let run = try runConvert([raw(source.path), raw(dest.path), raw(validKeyHex)])

            #expect(
                run.stdout == Data("drawers=7 kg_facts=3 tunnels=5 recall_trace=11\n".utf8),
                "stdout must be the exact counts line")
            expectNoBreaches(successBreaches(
                "valid key", run, dest: dest, verifyKeyHex: validKeyHex, expected: counts(rows)))
        }
    }

    /// Either case is accepted. An upper-case and mixed-case key exports, and the destination opens
    /// with the lower-case form of the same bytes. The key decodes to 16 bytes of 0xAB then 16 bytes
    /// of 0xCD, so the destination opens only if both halves decode correctly.
    @Test func acceptsUpperAndMixedCaseHex() throws {
        try withScratch("accepts-case") { dir in
            let rows = [2, 4, 6, 8]
            let source = try plaintextSource(in: dir, rows: rows)
            let dest = dir.appendingPathComponent("dest.sqlite")
            let keyHex = String(repeating: "AB", count: 16) + String(repeating: "cd", count: 16)

            let run = try runConvert([raw(source.path), raw(dest.path), raw(keyHex)])

            expectNoBreaches(successBreaches(
                "mixed-case key", run, dest: dest,
                verifyKeyHex: keyHex.lowercased(), expected: counts(rows)))
        }
    }
}
