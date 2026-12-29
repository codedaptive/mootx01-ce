// ServeFormatStampCheckTests.swift
//
// The format-stamp check on an existing estate, Swift port (R-287 item 3).
//
// `ServeCommand.isNewEstate` classifies the database file with `EstateOpenPosture.fileState`
// before the SQLite open. A NEW estate is `.absent` (no file, or a directory at the path) or
// `.empty` (a zero-length main file with no sidecar holding bytes). Every other result,
// `.plaintext` or `.ciphertext`, is an EXISTING estate; a zero-length main file beside a
// non-empty `-wal` or `-journal` classifies `.ciphertext` and so is existing. Serve checks an existing estate's stamp with
// `EstateFormatStore.requireCurrent()` right after the raw storage open and before
// Estate.create, kit.open, preparation, manifest refresh and PID-marker writes. Connection
// setup (directories, file attributes, WAL pragma) is outside this guarantee. A stamp
// below the current format refuses with the migration catalog's offline-upgrade text, and
// a stamp above it refuses as unsupported. A refusal leaves the database bytes and
// `estate.json` as they were, leaves no `-wal` holding bytes, and creates nothing in the
// estate directory except SQLite sidecars and `queue.sqlite`.
//
// A NEW estate (`.absent` or `.empty`) keeps the whole creation path: the estate
// is created, the migration catalog's current layout stamps it current, and the manifest is
// written. An open of an existing current estate does not rewrite its manifest.
//
// Expected texts are built from GeniusLocusKit's `GLKMigrationCatalogError`
// descriptions, not typed out, so a wording change in the library shows up here as a
// failure only when the serve stops printing the library's text.
//
// Fixtures: each estate is provisioned at the current format, then its stamp row is
// rewritten with raw SQLite and the WAL is checkpointed. Every connection is closed,
// and the sidecars are checked gone, before any byte snapshot is taken. Otherwise a
// checkpoint on close would change the main file between the snapshot and the open.
//
// Scope:
// - Transient estates only (`--db <dir>`): identity in memory, plaintext. Nothing
//   reaches the Keychain, an installer or the network (S-161, R288).
// - Stdio and HTTP serves run in this process through `MultiEstateMountCLI.run`. An HTTP
//   serve that must refuse is given an explicit port that this process holds open for the
//   run, so a serve that reached its bind would fail on that port instead of refusing. An
//   HTTP serve with mounts runs through `MountSkipServe.run` (MountSkipServe.swift):
//   its transport seam records the served estates and returns, so the serve ends normally
//   without binding, and its mounts open with an in-memory identity key store.
// - `--http auto` is pinned against source, in this target's
//   ServeFormatStampSourceTests.swift: its port hunt binds real loopback ports.
// - The live-resident refusal is pinned against source there too: a live resident must be a
//   process whose executable is named mootx01 (`ProcessIdentity.isLiveProcess`).
// - --mount refusal order is covered by MultiEstateMountServeTests.swift,
//   MultiEstateMountServeTests+Transport.swift and MultiEstateMountServeTests+CatalogNames.swift.
// - The success-path tests run with `MOOTX01_SUBJECT_RIDER=0`, so no on-device model
//   producer is registered on the machine that runs them.
// One behaviour's tests, kept whole: the small-files test rule allows up to 300 lines.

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

// MARK: - The check on an existing estate

@Suite("ServeFormatStampCheckTests: an existing estate is checked, never prepared", .catalogScope, .sharesProcessEnvironment, .quietOutput)
struct ServeFormatStampCheckTests {

    // MARK: HTTP refusals, run in process with an explicit port

    // slow: this is the first serve in the process, and the first serve pays the one-time
    // runtime warm-up. It measured 6.7 s and 12.3 s on this machine in two quiet runs and
    // 27.5 s while the machine was loaded by other builds. The estate provision (about 1 s
    // when the machine is quiet) and the refusal are the rest.
    @Test("serve --http <port> against a stale-stamp estate with a stale PID marker refuses before the marker is removed and before the port is bound")
    func httpExplicitPortStaleStampRefusesBeforeTheMarkerIsTouched() async throws {
        let scratch = try MultiEstateMountScratch()
        defer { scratch.tearDown() }
        let directory = scratch.estates.appendingPathComponent("stale-served", isDirectory: true)
        let record = try await FormatStampFixture.provisionCurrent(at: directory, name: "stale-served")
        try FormatStampFixture.restamp(record, to: FormatStampFixture.olderVersion)
        // The marker has the three lines a resident writes, and names a pid that is not running.
        #expect(!ProcessIdentity.isLiveProcess(FormatStampFixture.deadPID),
                "fixture: the marker's pid must not be running")
        let deadMarker = ResidentMarker(
            pid: FormatStampFixture.deadPID, startToken: 4242, port: FormatStampFixture.staleStampPort)
        try Data(deadMarker.fileText.utf8).write(to: record.pidURL)
        let markerBefore = try Data(contentsOf: record.pidURL)
        let before = try FormatStampSnapshot(record)
        let held = try FormatStampFixture.holdLoopbackPort(FormatStampFixture.staleStampPort)
        defer { Darwin.close(held) }

        let run = try await MultiEstateMountCLI.run(
            ["serve", "--http", "\(FormatStampFixture.staleStampPort)", "--db", directory.path], in: scratch)

        FormatStampExpect.refused(
            run, line: FormatStampText.servedLine(record, chain: FormatStampText.upgradeRequired))
        let markerAfter = try? Data(contentsOf: record.pidURL)
        #expect(markerAfter == markerBefore,
                "the stale PID marker's bytes changed under a refused serve")
        try FormatStampExpect.untouched(record, before: before)
    }

    // The R-301 gate. slow: three estates are provisioned (GeniusLocusKit's provision is the
    // bulk of the time), then one resident serve starts, opens the served estate and the good
    // mount, starts their hosts, and stops when the transport seam returns.
    @Test("serve --http with a stale --mount and a good --mount serves the default estate and the good mount, reports the stale one, and exits 0 when the transport ends")
    func httpStaleMountIsSkippedAndTheServeCarriesOn() async throws {
        let scratch = try MultiEstateMountScratch()
        defer { scratch.tearDown() }
        let served = try await FormatStampFixture.provisionCurrent(
            at: scratch.estates.appendingPathComponent("served", isDirectory: true), name: "served")
        let staleRecord = try scratch.addEstate("stale", manifest: true)
        let stale = try await FormatStampFixture.provisionCurrent(at: staleRecord.directory, name: "stale")
        try FormatStampFixture.restamp(stale, to: FormatStampFixture.olderVersion)
        let staleBefore = try FormatStampSnapshot(stale)
        let goodRecord = try scratch.addEstate("good", manifest: true)
        _ = try await FormatStampFixture.provisionCurrent(at: goodRecord.directory, name: "good")
        let line = MountSkipServe.skipLine(
            "stale", reason: FormatStampText.mountDescription(stale, chain: FormatStampText.upgradeRequired),
            recorded: false, flagged: true)

        let (run, roster) = try await MountSkipServe.run(
            ["serve", "--http", "\(FormatStampFixture.staleMountPort)", "--db", served.directory.path,
             "--mount", "stale", "--mount", "good"],
            in: scratch)

        // The resident serves the default estate and the good mount, and not the stale one,
        // and the stale mount's skip line is also its warning-level platform-log entry.
        MountSkipServe.expectCarriedOn(
            run, roster: roster, skip: line, paths: ServeMounts.privatePaths(of: stale), served: ["served", "good"])
        try FormatStampExpect.untouched(stale, before: staleBefore)
    }

    // The default-estate half of R-301. slow: two estates are provisioned (GeniusLocusKit's
    // provision is the bulk of the time) before the serve that refuses the served estate.
    @Test("serve --http whose default estate will not open exits 1 with its own refusal and serves nothing, the good mount included")
    func httpDefaultEstateThatWillNotOpenServesNothing() async throws {
        let scratch = try MultiEstateMountScratch()
        defer { scratch.tearDown() }
        let served = try await FormatStampFixture.provisionCurrent(
            at: scratch.estates.appendingPathComponent("served", isDirectory: true), name: "served")
        try FormatStampFixture.restamp(served, to: FormatStampFixture.olderVersion)
        let servedBefore = try FormatStampSnapshot(served)
        let goodRecord = try scratch.addEstate("good", manifest: true)
        let good = try await FormatStampFixture.provisionCurrent(at: goodRecord.directory, name: "good")
        let goodBefore = try FormatStampSnapshot(good)

        let (run, roster) = try await MountSkipServe.run(
            ["serve", "--http", "\(FormatStampFixture.staleMountPort)", "--db", served.directory.path,
             "--mount", "good"],
            in: scratch)

        FormatStampExpect.refused(
            run, line: FormatStampText.servedLine(served, chain: FormatStampText.upgradeRequired))
        #expect(roster == nil, "a default estate that will not open serves nothing")
        #expect(!run.stderr.contains("skipped"), "the good mount is not reported; stderr was: \(run.stderr)")
        #expect(run.platformLog.isEmpty, "nothing was skipped, so nothing is platform-logged: \(run.platformLog)")
        try FormatStampExpect.untouched(served, before: servedBefore)
        try FormatStampExpect.untouched(good, before: goodBefore)
    }
}

#endif
