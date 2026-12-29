// DbDeleteAuthenticationTests+LiveResident.swift
//
// The db delete authentication suite's live-resident checks (ruling R-242 item 2):
// the directory guard refuses first, a live resident refuses last, a stale marker
// is not a refusal.
// One behaviour's tests, kept whole: the small-files test rule allows up to 300 lines.

#if os(macOS)
import ArgumentParser
import AriaMCP
import Darwin
import Foundation
import Testing
@_spi(Testing) import GeniusLocusKit
import LocusKit
import MootInstallerCore
import PersistenceKit
import PersistenceKitSQLite
@testable import mootx01

extension DrainClosesEstateTests.DbDeleteAuthenticationTests {
    /// Twin of the Rust `commands::db::tests::symlinked_estate_directory_refused_before_live_resident`.
    @Test("a symlinked estate directory refuses before a live-resident probe, and nothing is removed")
    func symlinkedEstateDirectoryRefusedBeforeLiveResident() async throws {
        var scratch = try Scratch()
        defer { scratch.tearDown() }
        let record = scratch.victim
        let marker = ResidentMarker(pid: 4242, startToken: 1_758_400_000_123_456, port: 4243)
        try marker.write(to: record.pidURL)
        let entries = Self.entryNames(record.directory)
        let contents = try entries.map { try Data(contentsOf: record.directory.appendingPathComponent($0)) }
        let holder = record.directory.deletingLastPathComponent().appendingPathComponent("holder", isDirectory: true)
        try FileManager.default.moveItem(at: record.directory, to: holder)
        try FileManager.default.createSymbolicLink(at: record.directory, withDestinationURL: holder)
        let authority = StubAuthority(.allow)
        var liveQueries: [URL] = []
        var cleanupCalls: [String] = []
        var lines: [String] = []
        var thrown: Error?

        try #require(scratch.catalogIsScratch, "the catalog must be the scratch one before a delete")
        do {
            try await DbDeleteCommand.performDelete(
                name: "victim", yes: true, authority: authority,
                confirm: { _ in false },
                disposeKey: { _ in cleanupCalls.append("db key"); return [] },
                readEstateID: { _ in cleanupCalls.append("estate-ID read"); return Self.estateID },
                disposeIdentityKey: { _ in cleanupCalls.append("identity key") },
                catalog: &scratch.catalog,
                report: { lines.append($0) },
                removeEntry: { entry in
                    cleanupCalls.append("entry removal")
                    try FileManager.default.removeItem(at: entry)
                },
                // Both guards would refuse: probing first must not replace the
                // directory's exact refusal with the live-resident refusal.
                liveResident: { liveQueries.append($0); return marker })
        } catch {
            thrown = error
        }

        let message = thrown.map { String(describing: $0) } ?? "no error was thrown"
        #expect(message == "cannot delete estate 'victim': '\(record.directory.path)' is a symbolic link, not an estate directory; nothing was removed and the link is left in place")
        #expect(thrown is DbRefusal)
        #expect(authority.requestedTiers == [.secret], "authentication runs before the directory refusal")
        #expect(liveQueries.isEmpty, "the directory guard refuses before the live-resident probe")
        #expect(cleanupCalls.isEmpty, "the UUID read, both key disposals and entry removal are never reached")
        #expect(lines.isEmpty, "the refusal prints no success line")
        #expect(try FileManager.default.destinationOfSymbolicLink(atPath: record.directory.path) == holder.path)
        #expect(Self.entryNames(holder) == entries, "the link's target keeps every estate entry")
        #expect(try entries.map { try Data(contentsOf: holder.appendingPathComponent($0)) } == contents,
                "the database, manifest and resident marker retain their exact bytes")
        #expect(scratch.catalog.record(named: "victim") == record)
        try #require(scratch.catalogIsScratch)
        #expect(try persisted().record(named: "victim") == record)
    }

    /// Twin of the Rust `commands::db::tests::live_resident_refused_and_nothing_removed`.
    /// Ruling R-242 item 2: an injected live marker (pid 4242) refuses the delete
    /// as its last check, after authentication and the directory guard, before
    /// the estate-ID read and the identity-key disposal. Nothing is removed.
    @Test("a live resident named by the estate's marker refuses the delete as its last check, and nothing is removed")
    func liveResidentRefusedAndNothingRemoved() async throws {
        var scratch = try Scratch()
        defer { scratch.tearDown() }
        let record = scratch.victim
        let marker = ResidentMarker(pid: 4242, startToken: 1_758_400_000_123_456, port: 4243)
        try marker.write(to: record.pidURL)
        let entries = Self.entryNames(record.directory)
        let authority = StubAuthority(.allow)
        var liveQueries: [URL] = []
        var estateIDReads = 0
        var identityDisposals = 0
        var keyDisposals = 0
        var lines: [String] = []
        var thrown: Error?

        try #require(scratch.catalogIsScratch, "the catalog must be the scratch one before a delete")
        do {
            try await DbDeleteCommand.performDelete(
                name: "victim", yes: true, authority: authority,
                confirm: { _ in false },
                disposeKey: { _ in keyDisposals += 1; return [] },
                readEstateID: { _ in estateIDReads += 1; return Self.estateID },
                disposeIdentityKey: { _ in identityDisposals += 1 },
                catalog: &scratch.catalog,
                report: { lines.append($0) },
                liveResident: { liveQueries.append($0); return marker })
        } catch {
            thrown = error
        }

        let refusal = thrown as? DbRefusal
        #expect(refusal == DbRefusal("cannot delete estate 'victim': mootx01 process 4242 is serving it; stop that process and rerun; nothing was removed"))
        #expect(liveQueries.map(\.path) == [record.directory.standardizedFileURL.appendingPathComponent("estate.pid").path],
                "the liveness seam is asked about the estate's own marker, in its standardized directory")
        #expect(authority.requestedTiers == [.secret], "authentication runs before the liveness refusal")
        #expect(estateIDReads == 0, "the liveness refusal comes before the estate-ID read")
        #expect(identityDisposals == 0, "the identity key is not disposed of")
        #expect(keyDisposals == 0, "the db key is not disposed of")
        #expect(lines.isEmpty, "the refusal prints no success line")
        #expect(Self.entryNames(record.directory) == entries, "every estate entry stays, the marker included")
        #expect(try String(contentsOf: record.databaseURL, encoding: .utf8) == "estate-bytes")
        #expect(scratch.catalog.record(named: "victim") == record)
        try #require(scratch.catalogIsScratch)
        #expect(try persisted().record(named: "victim") == record)
    }

    /// Twin of the Rust `commands::db::tests::stale_marker_is_not_refused`.
    /// Ruling R-242 item 2: a stale marker names no resident, so it is not a
    /// refusal, and the delete removes it with the other entries. No liveness
    /// seam is injected, so the real `ServeCommand.liveResident(pidURL:)` runs.
    @Test("a stale estate marker, with a dead pid and no start token, is not a refusal and is removed with the other entries")
    func staleMarkerIsNotRefused() async throws {
        var scratch = try Scratch()
        defer { scratch.tearDown() }
        let record = scratch.victim
        // Pid 2_147_000_000 is not a live process, and a marker with no start
        // token never names a resident whatever the pid is.
        try ResidentMarker(pid: 2_147_000_000, startToken: nil, port: nil).write(to: record.pidURL)
        var lines: [String] = []

        try #require(scratch.catalogIsScratch, "the catalog must be the scratch one before a delete")
        try await DbDeleteCommand.performDelete(
            name: "victim", yes: true, authority: StubAuthority(.allow),
            confirm: { _ in false }, disposeKey: { _ in [] },
            readEstateID: { _ in Self.estateID }, disposeIdentityKey: { _ in },
            catalog: &scratch.catalog, report: { lines.append($0) })

        #expect(lines == ["Estate 'victim' deleted."], "a stale marker is not a refusal")
        #expect(!FileManager.default.fileExists(atPath: record.pidURL.path), "the stale marker goes with the other entries")
        #expect(!FileManager.default.fileExists(atPath: record.directory.path))
        #expect(scratch.catalog.record(named: "victim") == nil)
        try #require(scratch.catalogIsScratch)
        #expect(try persisted().record(named: "victim") == nil)
    }
}
#endif
