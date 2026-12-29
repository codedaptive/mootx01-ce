// ServeFormatStampCheckTests+FrozenOpen.swift
//
// ServeFormatStampCheckTests: `serve --frozen` over stdio of a current estate leaves its
// bytes as they were (T7).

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

    // MARK: frozen open of a current estate (T7)

    // Exercise `serve --frozen` itself over stdio on a current transient estate
    // (no Keychain, no port, no network). Standard input is at
    // end-of-file, so the serve passes its checks, opens the estate frozen, serves until EOF
    // and exits 0. The estate must come out as it went in: the database and `estate.json`
    // bytes, no `-wal` holding bytes, and no new name except SQLite sidecars and
    // `queue.sqlite`, which the frozen stdio serve creates (`mountDreamingQueue`; CLI_SPEC
    // § 4 I-2 and I-3, an open defect recorded there).
    // slow: end-to-end product validation (live estate, FDC build). One estate is provisioned before the frozen serve opens and wires it (GeniusLocusKit's provision is the bulk of the time).
    @Test("serve --frozen over stdio of a current estate exits 0 at end of standard input and leaves the estate's bytes as they were")
    func frozenStdioServeOfACurrentEstateSucceedsWithoutWriting() async throws {
        let scratch = try MultiEstateMountScratch()
        defer { scratch.tearDown() }
        let directory = scratch.estates.appendingPathComponent("frozen-serve-current", isDirectory: true)
        let record = try await FormatStampFixture.provisionCurrent(at: directory, name: "frozen-serve-current")
        let before = try FormatStampSnapshot(record)

        let run = try await FormatStampFixture.withSubjectRiderOff {
            try await FormatStampFixture.withStandardInputAtEnd {
                try await MultiEstateMountCLI.run(["serve", "--frozen", "--db", directory.path], in: scratch)
            }
        }

        #expect(!run.timedOut, "the run did not finish")
        #expect(run.exit == 0, "a frozen serve of a current estate exits 0 at end of standard input; stderr was: \(run.stderr)")
        let lines = run.stderr.components(separatedBy: "\n")
        #expect(lines.contains("mootx01 serve exiting (stdin closed)"),
                "the stdio serve ends when standard input ends; stderr was: \(run.stderr)")
        #expect(!run.stderr.contains("first-run: creating estate"),
                "an existing estate is not created again; stderr was: \(run.stderr)")
        let after = try FormatStampSnapshot(record)
        #expect(after.database == before.database, "the estate database bytes changed under a frozen serve")
        #expect(after.manifest == before.manifest, "estate.json changed under a frozen serve")
        let walLength = after.wal?.count ?? 0
        #expect(walLength == 0, "a frozen serve left a -wal of \(walLength) bytes beside the database")
        let unexpected = after.names.subtracting(before.names)
            .filter { !FormatStampSnapshot.isAllowedNewName($0) }
            .sorted()
        #expect(unexpected.isEmpty,
                "a frozen serve created files beyond the SQLite sidecars and queue.sqlite: \(unexpected)")
        let stamp = try await FormatStampFixture.formatStamp(of: record)
        #expect(stamp == .current, "the stamp stays at the current format")
    }
}

#endif
