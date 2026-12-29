// ServeFormatStampCheckTests+StdioStamp.swift
//
// ServeFormatStampCheckTests: a stdio serve of an estate stamped older or newer than the
// runtime refuses before any write (T1 to T3).

#if os(macOS)
import Foundation
import SQLite3
import Testing
@_spi(Testing) import GeniusLocusKit
import GeniusLocusKitSchemaMigrations
import LocusKit
import MootEstateOpen
@testable import MootInstallerCore
import PersistenceKit
import PersistenceKitSQLite
@testable import mootx01

extension ServeFormatStampCheckTests {

    // MARK: stdio serve (T1 to T3)

    // slow: one estate is provisioned (GeniusLocusKit's provision is the bulk of the time)
    // before the serve that refuses it.
    @Test("stdio serve of an estate stamped older than the runtime refuses before any write")
    func stdioServeRefusesAnOlderStampBeforeAnyWrite() async throws {
        let scratch = try MultiEstateMountScratch()
        defer { scratch.tearDown() }
        let directory = scratch.estates.appendingPathComponent("older", isDirectory: true)
        let record = try await FormatStampFixture.provisionCurrent(at: directory, name: "older")
        try FormatStampFixture.restamp(record, to: FormatStampFixture.olderVersion)
        let before = try FormatStampSnapshot(record)

        let run = try await MultiEstateMountCLI.run(["serve", "--db", directory.path], in: scratch)

        FormatStampExpect.refused(
            run, line: FormatStampText.servedLine(record, chain: FormatStampText.upgradeRequired))
        try FormatStampExpect.untouched(record, before: before)
    }

    // slow: one estate is provisioned (GeniusLocusKit's provision is the bulk of the time)
    // before the frozen serve that refuses it; measured 5.9 s with the machine under load.
    @Test("frozen stdio serve of an estate stamped older than the runtime refuses before any write")
    func frozenStdioServeRefusesAnOlderStampBeforeAnyWrite() async throws {
        let scratch = try MultiEstateMountScratch()
        defer { scratch.tearDown() }
        let directory = scratch.estates.appendingPathComponent("older-frozen", isDirectory: true)
        let record = try await FormatStampFixture.provisionCurrent(at: directory, name: "older-frozen")
        try FormatStampFixture.restamp(record, to: FormatStampFixture.olderVersion)
        let before = try FormatStampSnapshot(record)

        let run = try await MultiEstateMountCLI.run(
            ["serve", "--frozen", "--db", directory.path], in: scratch)

        FormatStampExpect.refused(
            run, line: FormatStampText.servedLine(record, chain: FormatStampText.upgradeRequired))
        try FormatStampExpect.untouched(record, before: before)
    }

    // slow: one estate is provisioned (GeniusLocusKit's provision is the bulk of the time)
    // before the serve that refuses it; measured 5.3 s with the machine under load.
    @Test("stdio serve of an estate stamped newer than the runtime refuses as unsupported before any write")
    func stdioServeRefusesANewerStampBeforeAnyWrite() async throws {
        let scratch = try MultiEstateMountScratch()
        defer { scratch.tearDown() }
        let directory = scratch.estates.appendingPathComponent("newer", isDirectory: true)
        let record = try await FormatStampFixture.provisionCurrent(at: directory, name: "newer")
        try FormatStampFixture.restamp(record, to: FormatStampFixture.newerVersion)
        let before = try FormatStampSnapshot(record)

        let run = try await MultiEstateMountCLI.run(["serve", "--db", directory.path], in: scratch)

        FormatStampExpect.refused(
            run, line: FormatStampText.servedLine(
                record, chain: FormatStampText.unsupportedFuture(FormatStampFixture.newerVersion)))
        try FormatStampExpect.untouched(record, before: before)
    }
}

#endif
