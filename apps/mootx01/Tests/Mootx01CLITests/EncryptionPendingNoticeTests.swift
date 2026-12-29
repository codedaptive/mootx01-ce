// EncryptionPendingNoticeTests.swift
//
// The encryption-pending notice in the Swift port: a registered SQLite estate whose file is
// still plaintext while a key exists for it. The text is GeniusLocusKit's
// `EstateOpenPosture.encryptionPendingNotice`. These tests assert the full
// string, so a drift from the Rust port's `ENCRYPTION_PENDING_NOTICE` fails
// here.
//
// A unit test cannot provision a real Keychain key for a plaintext file, so the
// probe is injected. Pinned here by behaviour: what each command writes for a
// pending, clear or failed check, and that a failed check never throws, so the
// command goes on. Pinned only by source: that `db list` and `db open` call
// `EncryptionPendingNotice.dbReport`; that `serve`, `drain` and `dream` call
// `EncryptionPendingNotice.commandLines` after `EstateOpenPosture.resolveWithKeyOrigin(for:)`
// and before the estate opens; and that `EstateOpenPosture.encryptionPending(for:)`
// is the default probe in `EncryptionPendingNotice.swift`.
// One behaviour's tests, kept whole: the small-files test rule allows up to 300 lines.

#if os(macOS)
import Foundation
import Testing
import GeniusLocusKit
@testable import mootx01

/// A probe failure, as a locked Keychain would raise it.
private struct KeychainLocked: Error, CustomStringConvertible {
    var description: String { "keychain locked" }
}

@Suite("R-32 encryption-pending notice")
struct EncryptionPendingNoticeTests {

    private let record = EstateRecord(
        name: "work",
        directory: URL(fileURLWithPath: "/nonexistent/mootx01-gate/estates/work")
    )

    @Test func theNoticeIsTheLibraryWording() {
        #expect(EstateOpenPosture.encryptionPendingNotice == "encryption pending: run mootx01 upgrade")
    }

    @Test func dbListIndentsThePendingLineUnderItsRow() {
        let report = EncryptionPendingNotice.dbReport(for: record, indent: "    ", probe: { _ in true })
        #expect(report == EncryptionPendingNotice.DbReport(
            stdout: "    encryption pending: run mootx01 upgrade", stderr: nil))
    }

    @Test func dbOpenPrintsTheBareLineWhenPending() {
        let report = EncryptionPendingNotice.dbReport(for: record, indent: "", probe: { _ in true })
        #expect(report == EncryptionPendingNotice.DbReport(
            stdout: "encryption pending: run mootx01 upgrade", stderr: nil))
    }

    @Test func aClearEstatePrintsNothing() {
        let report = EncryptionPendingNotice.dbReport(for: record, indent: "    ", probe: { _ in false })
        #expect(report == EncryptionPendingNotice.DbReport(stdout: nil, stderr: nil))
    }

    @Test func aFailedCheckWarnsAndPrintsNoNoticeLine() {
        // dbReport does not throw: a failed check is a warning and the command
        // goes on. The call below has no `try`, so the compiler enforces that.
        let report = EncryptionPendingNotice.dbReport(
            for: record, indent: "    ", probe: { _ in throw KeychainLocked() })
        #expect(report == EncryptionPendingNotice.DbReport(
            stdout: nil,
            stderr: "warning: could not check encryption posture for 'work': keychain locked"))
    }

    @Test func serveDrainAndDreamNameTheirCommand() {
        for command in ["serve", "drain", "dream"] {
            let lines = EncryptionPendingNotice.commandLines(
                command: command, for: record, probe: { _ in true })
            #expect(lines == ["mootx01 \(command): encryption pending: run mootx01 upgrade"])
        }
    }

    @Test func aClearEstateLogsNothingForAServiceCommand() {
        let lines = EncryptionPendingNotice.commandLines(
            command: "drain", for: record, probe: { _ in false })
        #expect(lines.isEmpty)
    }

    @Test func aFailedCheckInAServiceCommandWarnsAndContinues() {
        let lines = EncryptionPendingNotice.commandLines(
            command: "dream", for: record, probe: { _ in throw KeychainLocked() })
        #expect(lines == ["mootx01 dream: could not check encryption pending: keychain locked"])
    }

    // MARK: - Source shape
    //
    // The behavioural tests above inject the probe, so they cannot see whether a
    // command calls the helper at all. These read the command sources, as
    // UpgradeCommandSourceTests does, and fail if a call is dropped or moved to the
    // wrong side of the open, or left without the real probe.

    private static func commandSource(_ name: String) throws -> String {
        try String(contentsOf: commandsDirectoryURL.appendingPathComponent(name), encoding: .utf8)
    }

    /// The text from the first `start` marker up to the first `end` marker after
    /// it. A missing marker is a failure, so a renamed struct cannot pass by
    /// leaving an empty section that contains nothing.
    private static func section(of source: String, from start: String, to end: String) throws -> Substring {
        let opening = try #require(source.range(of: start), "\(start) is not in the source")
        let closing = try #require(
            source.range(of: end, range: opening.upperBound..<source.endIndex),
            "\(end) does not follow \(start)")
        return source[opening.lowerBound..<closing.lowerBound]
    }

    /// The first occurrence of `needle` in `source`, or a failure naming the file.
    private static func firstRange(of needle: String, in source: String, file: String) throws -> Range<String.Index> {
        try #require(source.range(of: needle), "\(needle) is not in \(file)")
    }

    @Test("db list and db open call the shared report inside their own command")
    func dbListAndDbOpenCallTheSharedReport() throws {
        let source = try Self.commandSource("DbCommand.swift")
        let call = "EncryptionPendingNotice.dbReport(for: record, indent:"
        let list = try Self.section(of: source, from: "struct DbListCommand", to: "// MARK: - db open <name>")
        let open = try Self.section(of: source, from: "struct DbOpenCommand", to: "// MARK: - db delete <name>")
        #expect(list.contains(call), "DbListCommand does not call EncryptionPendingNotice.dbReport")
        #expect(open.contains(call), "DbOpenCommand does not call EncryptionPendingNotice.dbReport")
    }

    @Test("serve, drain and dream name the pending estate after the posture resolves and before the estate opens")
    func serviceCommandsNameThePendingEstateBeforeTheOpen() throws {
        for (file, command) in [
            ("ServeCommand.swift", "serve"),
            ("DrainCommand.swift", "drain"),
            ("DreamCommand.swift", "dream"),
        ] {
            let source = try Self.commandSource(file)
            #expect(!source.contains("EstateOpenPosture.resolve(for:"),
                    "\(file): the retired EstateOpenPosture.resolve(for:) call must be gone")
            let resolve = try Self.firstRange(of: "EstateOpenPosture.resolveWithKeyOrigin(for:", in: source, file: file)
            let notice = try Self.firstRange(
                of: "EncryptionPendingNotice.commandLines(command: \"\(command)\", for: estate)",
                in: source, file: file)
            let open = try Self.firstRange(of: "SQLiteStorage(configuration:", in: source, file: file)
            #expect(resolve.lowerBound < notice.lowerBound,
                    "\(file): the notice must follow EstateOpenPosture.resolveWithKeyOrigin(for:)")
            #expect(notice.lowerBound < open.lowerBound,
                    "\(file): the notice must precede SQLiteStorage(configuration:)")
        }
    }

    @Test("both helpers default to the real EstateOpenPosture.encryptionPending(for:) probe")
    func theHelpersDefaultToTheRealProbe() throws {
        let source = try Self.commandSource("EncryptionPendingNotice.swift")
        let probe = "probe: Probe = EstateOpenPosture.encryptionPending(for:)"
        #expect(source.components(separatedBy: probe).count - 1 == 2,
                "dbReport and commandLines must each default to EstateOpenPosture.encryptionPending(for:)")
    }
}
#endif
