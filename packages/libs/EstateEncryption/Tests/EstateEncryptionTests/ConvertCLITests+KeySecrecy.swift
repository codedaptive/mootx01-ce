// ConvertCLITests+KeySecrecy.swift
//
// The key text never reaches stdout or stderr, in any mode of the convert binary.

import Foundation
import Testing
import EstateEncryptionTestSupport

extension ConvertCLITests {

    // MARK: - Key secrecy (all modes)

    /// The key never reaches stdout or stderr in any mode. Each run below carries a key the test
    /// knows, and the key's full text and its first eight digits must appear on neither stream. The
    /// runs cover a successful convert, a same-file refusal, a refused key, a successful verify, a
    /// wrong-key verify, a refused key in verify mode and a usage error that carries a key. Each run
    /// also has its exit status checked, so a run that produced no output (a stub, or a binary that
    /// exited before reading its arguments) fails here rather than passing on empty streams.
    @Test func aKeyIsNeverWrittenToStdoutOrStderrInAnyMode() throws {
        try withScratch("key-never-printed") { dir in
            let source = try plaintextSource(in: dir)
            let estateDir = dir.appendingPathComponent("estate-fixture", isDirectory: true)
            try FileManager.default.createDirectory(at: estateDir, withIntermediateDirectories: true)
            let estate = try ciphertextEstate(in: estateDir)
            let refusedKey = "not-a-key-" + String(repeating: "x", count: 54)
            let successDest = dir.appendingPathComponent("key-success.sqlite")
            let refusedDest = dir.appendingPathComponent("key-refused.sqlite")

            let runs: [(label: String, run: ConvertRun, keyHex: String, exit: Int32)] = [
                ("convert success", try runConvert(
                    [raw(source.path), raw(successDest.path), raw(validKeyHex)]), validKeyHex, 0),
                ("convert same file", try runConvert(
                    [raw(source.path), raw(source.path), raw(validKeyHex)]), validKeyHex, 1),
                ("convert refused key", try runConvert(
                    [raw(source.path), raw(refusedDest.path), raw(refusedKey)]), refusedKey, 2),
                ("verify ok", try runConvert(
                    [raw("--verify"), raw(estate.path), raw(validKeyHex)]), validKeyHex, 0),
                ("verify wrong key", try runConvert(
                    [raw("--verify"), raw(estate.path), raw(wrongKeyHex)]), wrongKeyHex, 1),
                ("verify refused key", try runConvert(
                    [raw("--verify"), raw(estate.path), raw(refusedKey)]), refusedKey, 2),
                ("usage with a key", try runConvert(
                    [raw(source.path), raw(refusedDest.path), raw(validKeyHex), raw("extra")]), validKeyHex, 2),
            ]

            var breaches: [String] = []
            for entry in runs {
                if entry.run.exitCode != entry.exit {
                    let got = entry.run.exitCode.map { String($0) } ?? "a signal"
                    breaches.append("\(entry.label): exit \(got), want \(entry.exit)")
                }
                breaches += keyLeakBreaches(entry.label, entry.run, keyHex: entry.keyHex)
            }
            expectNoBreaches(breaches)
        }
    }
}
