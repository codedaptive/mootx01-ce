// ConvertCLITests+Verify.swift
//
// The usage error for any argument count other than three, and the `--verify <db> <key-hex>`
// mode: the counts of an estate opened with the key, and the refusals of a wrong key, a
// plaintext file, a missing path and a malformed key. The binary runs as a child process.

import Foundation
import Testing
@testable import EstateEncryption
import EstateEncryptionTestSupport

/// The usage line for any argument count other than three.
private let usageLine = "usage: convert <source> <dest> <key-hex> | convert --verify <db> <key-hex>\n"

/// The stderr line for `--verify` on a path that is not an existing regular file.
private let verifyMissingLine = "convert: --verify needs an existing database file\n"

extension ConvertCLITests {

    // MARK: - Usage (both modes)

    /// Any argument count other than three is a usage error: exit 2, the one usage line exactly,
    /// empty stdout, and no file created. The vectors are 0, 1, 2 and 4 arguments. The 4-argument
    /// vector names a destination and a key, so a run that treats it as a conversion is caught by the
    /// destination check.
    @Test func usageIsPrintedForEveryArgumentCountOtherThanThree() throws {
        try withScratch("usage") { dir in
            let source = dir.appendingPathComponent("source.sqlite")
            let dest = dir.appendingPathComponent("dest.sqlite")
            let vectors: [(label: String, arguments: [[UInt8]])] = [
                ("0 arguments", []),
                ("1 argument", [raw("--verify")]),
                ("2 arguments", [raw(source.path), raw(dest.path)]),
                ("4 arguments", [raw(source.path), raw(dest.path), raw(validKeyHex), raw("extra")]),
            ]
            let entriesBefore = try directoryEntries(dir)
            var breaches: [String] = []
            for vector in vectors {
                let run = try runConvert(vector.arguments)
                breaches += outcomeBreaches(
                    vector.label, run, exit: badArgumentExit, stdout: "", stderr: usageLine)
            }
            if entryExists(dest.path) {
                breaches.append("a usage error created \(dest.path)")
            }
            if try directoryEntries(dir) != entriesBefore {
                breaches.append("a usage error changed the scratch directory")
            }
            expectNoBreaches(breaches)
        }
    }

    // MARK: - Verify mode

    /// A verify of an estate under the right key prints the counts line, exits 0, writes nothing to
    /// stderr, and leaves the database bytes unchanged. The counts match the source's known counts.
    @Test func verifyPrintsTheCountsOfAnEstateOpenedWithTheKey() throws {
        try withScratch("verify-ok") { dir in
            let rows = [7, 3, 5, 11]
            let estate = try ciphertextEstate(in: dir, rows: rows)
            let before = try #require(bytes(at: estate))

            let run = try runConvert([raw("--verify"), raw(estate.path), raw(validKeyHex)])

            var breaches = outcomeBreaches(
                "verify ok", run, exit: 0, stdout: "\(counts(rows))\n", stderr: "")
            if bytes(at: estate) != before {
                breaches.append("verify wrote to the database")
            }
            breaches += keyLeakBreaches("verify ok", run, keyHex: validKeyHex)
            expectNoBreaches(breaches)
        }
    }

    /// A verify under a valid key that is not the estate's key exits 1 with the library's description
    /// of the refusal, prints nothing on stdout, never prints the key, and leaves the database
    /// unchanged.
    @Test func verifyRefusesTheWrongKeyWithTheLibraryDescription() throws {
        try withScratch("verify-wrong-key") { dir in
            let estate = try ciphertextEstate(in: dir)
            let before = try #require(bytes(at: estate))
            let expected = try libraryFailureLine(atPath: estate.path, keyHex: wrongKeyHex)

            let run = try runConvert([raw("--verify"), raw(estate.path), raw(wrongKeyHex)])

            var breaches = outcomeBreaches(
                "verify wrong key", run, exit: failureExit, stdout: "", stderr: expected)
            breaches += keyLeakBreaches("verify wrong key", run, keyHex: wrongKeyHex)
            if bytes(at: estate) != before {
                breaches.append("verify wrote to the database")
            }
            expectNoBreaches(breaches)
        }
    }

    /// A verify of a plaintext file exits 1 with the library's description of the refusal and leaves
    /// the file as it was. A plaintext file is not an estate under any key.
    @Test func verifyRefusesAPlaintextFile() throws {
        try withScratch("verify-plaintext") { dir in
            let source = try plaintextSource(in: dir)
            let before = try #require(bytes(at: source))
            let expected = try libraryFailureLine(atPath: source.path, keyHex: validKeyHex)

            let run = try runConvert([raw("--verify"), raw(source.path), raw(validKeyHex)])

            var breaches = outcomeBreaches(
                "verify plaintext", run, exit: failureExit, stdout: "", stderr: expected)
            breaches += keyLeakBreaches("verify plaintext", run, keyHex: validKeyHex)
            breaches += sourceKeptBreaches(source, before: before)
            expectNoBreaches(breaches)
        }
    }

    /// A verify of a path that is not an existing file exits 1 with the fixed line, and creates
    /// nothing. The open would create a file, so the check comes before any open.
    @Test func verifyRefusesAMissingPathWithoutCreatingIt() throws {
        try withScratch("verify-missing") { dir in
            let missing = dir.appendingPathComponent("absent.sqlite")
            let entriesBefore = try directoryEntries(dir)

            let run = try runConvert([raw("--verify"), raw(missing.path), raw(validKeyHex)])

            var breaches = outcomeBreaches(
                "verify missing path", run, exit: failureExit, stdout: "", stderr: verifyMissingLine)
            if entryExists(missing.path) {
                breaches.append("verify created \(missing.path)")
            }
            if try directoryEntries(dir) != entriesBefore {
                breaches.append("verify changed the scratch directory")
            }
            expectNoBreaches(breaches)
        }
    }

    /// A malformed key in verify mode exits 2 with the same fixed key line as convert mode. The key
    /// check runs first, so it is the answer for a missing path too: nothing is created and no
    /// database is opened. The estate's bytes are unchanged.
    @Test func verifyRefusesABadKeyBeforeTheFileIsTouched() throws {
        try withScratch("verify-bad-key") { dir in
            let estate = try ciphertextEstate(in: dir)
            let before = try #require(bytes(at: estate))
            let missing = dir.appendingPathComponent("absent.sqlite")
            let entriesBefore = try directoryEntries(dir)
            let almost = String(repeating: "a", count: 63)
            var breaches: [String] = []

            for vector in [
                KeyVector("empty key", ""),
                KeyVector("63 chars 'a'", almost),
                KeyVector("64 chars ending in 'z'", almost + "z"),
            ] {
                let onEstate = try runConvert([raw("--verify"), raw(estate.path), vector.key])
                breaches += outcomeBreaches(
                    "\(vector.label) on the estate", onEstate,
                    exit: badArgumentExit, stdout: "", stderr: refusalLine)
                let onMissing = try runConvert([raw("--verify"), raw(missing.path), vector.key])
                breaches += outcomeBreaches(
                    "\(vector.label) on a missing path", onMissing,
                    exit: badArgumentExit, stdout: "", stderr: refusalLine)
            }
            if bytes(at: estate) != before {
                breaches.append("a refused verify changed the estate")
            }
            if entryExists(missing.path) {
                breaches.append("a refused verify created \(missing.path)")
            }
            if try directoryEntries(dir) != entriesBefore {
                breaches.append("a refused verify changed the scratch directory")
            }
            expectNoBreaches(breaches)
        }
    }
}
