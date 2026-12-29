// MultiEstateMountServeTests+RecordedMountNotice.swift
//
// MultiEstateMountServeTests: the notice a `--db` that is not the active estate prints for
// the recorded mounts it does not apply.

#if os(macOS)
import ArgumentParser
import Foundation
import MootInstallerCore
import Testing
@_spi(Testing) import GeniusLocusKit
@testable import mootx01

extension MultiEstateMountServeTests {

    // The notice (C4, mount set): a `--db` that is not the active estate on disk does not
    // apply the recorded mounts and says so on stderr, once, before the per-mount checks
    // run. The serve then skips the mount a per-mount check refuses and carries on.

    // slow: two estates are provisioned, then one resident serve starts and stops when the
    // transport seam returns.
    @Test("registered --db selections apply recorded mounts only for the active estate", arguments: [
        ("default", false, "mootx01 serve: recorded mounts not applied: serving 'default', not the active estate", false, ["default", "alpha"]),
        ("default", true, "mootx01 serve: recorded mounts not applied: serving 'default', not the active estate", false, ["default", "alpha"]),
        ("beta", false, "mootx01 serve: recorded mounts not applied: serving 'beta', not the active estate", true, ["beta"]),
    ])
    func registeredDbRecordedMountNotice(name: String, path: Bool, notice: String,
                                         noticeExpected: Bool, expectedRoster: [String]) async throws {
        let scratch = try MultiEstateMountScratch()
        defer { scratch.tearDown() }
        try scratch.setMounted("alpha")
        let before = try scratch.catalogBytes()
        let servedDirectory = try scratch.directoryPath(of: name)
        _ = try await FormatStampFixture.provisionCurrent(at: URL(fileURLWithPath: servedDirectory), name: name)
        _ = try await FormatStampFixture.provisionCurrent(
            at: URL(fileURLWithPath: scratch.directoryPath(of: "alpha")), name: "alpha")
        let db = path ? servedDirectory : name

        let (run, roster) = try await MountSkipServe.run(
            ["serve", "--db", db, "--http", "\(MountSkipServe.port)"], in: scratch)

        #expect(!run.timedOut)
        #expect(run.exit == 0, "stderr: \(run.stderr)")
        #expect(run.stderr.components(separatedBy: "\n").contains(notice) == noticeExpected)
        #expect(roster?.map(\.name) == expectedRoster)
        #expect(try scratch.catalogBytes() == before, "serve never writes the catalog")
    }

    @Test func recordedMountWithoutEstateJsonIsServed() async throws {
        let scratch = try MultiEstateMountScratch()
        defer { scratch.tearDown() }
        try scratch.setMounted("bare")
        let catalog = try scratch.load()
        _ = try await FormatStampFixture.provisionCurrent(at: catalog.active.directory, name: "default")
        let bare = try #require(catalog.record(named: "bare"))
        _ = try await FormatStampFixture.provisionCurrent(at: bare.directory, name: "bare")
        try #require(!FileManager.default.fileExists(atPath: bare.manifestURL.path))
        let before = try FormatStampFixture.names(in: bare.directory)
        let planned = try ServeMounts.plan(
            selected: catalog, db: nil, flagged: [], inMemory: false, http: true, frozen: false)
        #expect(planned.map { $0.record.name } == ["bare"])
        #expect(try FormatStampFixture.names(in: bare.directory) == before)

        let (run, roster) = try await MountSkipServe.run(
            ["serve", "--http", "\(MountSkipServe.port)"], in: scratch)
        #expect(run.exit == 0, "stderr: \(run.stderr)")
        #expect(roster?.map(\.name) == ["default", "bare"])
        #expect(!run.stderr.contains("mount 'bare' skipped:"))
        #expect(!FileManager.default.fileExists(atPath: bare.manifestURL.path))
    }

    @Test("a --db that is not the active estate names the recorded mounts it does not apply, then skips the mount a per-mount check refuses")
    func recordedMountsNotAppliedAreNamed() async throws {
        let scratch = try MultiEstateMountScratch()
        defer { scratch.tearDown() }
        try scratch.setMounted("alpha")
        let before = try scratch.catalogBytes()
        let directory = try scratch.removeDirectory(of: "bare")
        let served = try await FormatStampFixture.provisionCurrent(
            at: scratch.estates.appendingPathComponent("transient-dir/served", isDirectory: true), name: "served")
        let notice = "mootx01 serve: recorded mounts not applied: serving 'served', not the active estate"
        let skip = MountSkipServe.skipLine("bare", reason: "no estate at \(directory)", recorded: false, flagged: true)

        let (run, roster) = try await MountSkipServe.run(
            ["serve", "--db", served.directory.path, "--http", "\(MountSkipServe.port)", "--mount", "bare"],
            in: scratch)

        MountSkipServe.expectCarriedOn(
            run, roster: roster, skip: skip, paths: try MountSkipServe.paths(of: "bare", in: scratch), served: ["served"])
        #expect(run.stdout == "")
        // The serve prints other lines too, so the lines are searched, not compared whole.
        let lines = run.stderr.components(separatedBy: "\n")
        let noticeAt = lines.firstIndex(of: notice)
        let skipAt = lines.firstIndex(of: skip)
        #expect(noticeAt != nil, "the serve names the recorded mounts it does not apply, as one stderr line")
        if let noticeAt, let skipAt {
            #expect(noticeAt < skipAt, "the notice comes before the per-mount checks")
        }
        let after = try scratch.catalogBytes()
        #expect(after == before, "serve never writes the catalog")
    }
}

#endif
