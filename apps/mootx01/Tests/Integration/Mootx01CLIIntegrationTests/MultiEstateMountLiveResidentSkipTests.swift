// MultiEstateMountLiveResidentSkipTests.swift
//
// A mount that a live resident already serves is skipped and reported, its pid marker is
// left as it was, and the serve carries on with the default estate (R-301,
// MOOTX01_CLI_SPEC § 5.17). Swift port.
//
// Integration kind: the case starts a real stand-in resident process (a copy of /bin/sleep
// under a mootx01 name), writes its pid marker, and waits on that process at teardown, then
// runs a resident serve in this process through `MountSkipServe.run`, which binds the
// transport, identity and platform-log seams as this target's MountSkipServe.swift
// describes.

#if os(macOS)
import Foundation
import Testing
@_spi(Testing) import GeniusLocusKit
import LocusKit
import MootEstateOpen
import MootInstallerCore
import Mootx01TestSupport
@testable import mootx01

@Suite("MultiEstateMount: a mount that a live resident already serves is skipped", .catalogScope, .sharesProcessEnvironment, .quietOutput)
struct MultiEstateMountLiveResidentSkipTests {

    @Test("a mount that a live resident already serves is skipped and reported, its marker is left alone, and the serve carries on")
    func mountServedByALiveResidentIsSkipped() async throws {
        let scratch = try MultiEstateMountScratch()
        defer { scratch.tearDown() }
        let served = try await FormatStampFixture.provisionCurrent(
            at: scratch.estates.appendingPathComponent("served", isDirectory: true), name: "served")
        let alpha = try #require(try scratch.load().record(named: "alpha"))
        // A live resident is a process whose executable name starts with mootx01 and whose
        // start token matches its marker (`ResidentMarker.namesLiveResident`). A copy of
        // /bin/sleep under such a name stands in for one, for the length of the test.
        let standIn = scratch.root.appendingPathComponent("mootx01-resident-stand-in")
        try FileManager.default.copyItem(at: URL(fileURLWithPath: "/bin/sleep"), to: standIn)
        try adHocSign(standIn)
        let process = Process()
        process.executableURL = standIn
        process.arguments = ["600"]
        try process.run()
        defer {
            process.terminate()
            process.waitForExitByPollingIsRunning()
        }
        let marker = ResidentMarker(
            pid: process.processIdentifier,
            startToken: ProcessIdentity.startToken(of: process.processIdentifier),
            port: 4399)
        try Data(marker.fileText.utf8).write(to: alpha.pidURL)
        #expect(marker.namesLiveResident, "fixture: the marker must name a live resident")
        let markerBefore = try Data(contentsOf: alpha.pidURL)
        let line = MountSkipServe.skipLine("alpha", reason: "a live resident already serves it", recorded: false, flagged: true)

        let (run, roster) = try await MountSkipServe.run(
            ["serve", "--http", "\(MountSkipServe.port)", "--db", served.directory.path, "--mount", "alpha"],
            in: scratch)

        MountSkipServe.expectCarriedOn(
            run, roster: roster, skip: line, paths: ServeMounts.privatePaths(of: alpha), served: ["served"])
        #expect(try Data(contentsOf: alpha.pidURL) == markerBefore,
                "the live resident's marker is left as it was")
        #expect(!FileManager.default.fileExists(atPath: alpha.databaseURL.path),
                "nothing is written for a skipped mount")
    }
}

#endif
